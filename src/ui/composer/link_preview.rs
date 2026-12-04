// SPDX-License-Identifier: GPL-3.0-or-later

//! The link preview of the composer: find it, show it, and change its options.

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::prelude::*;
use gtk::{gio, glib};
use telegraph_core::{CanSend, Debounce, LinkPreviewData, PreviewMedia, PreviewSettings};

use super::imp::TelegraphComposer;
use crate::session::{Chat, ChatType};
use crate::ui::request::run_on_runtime;

/// The composer asks for a preview after the input is quiet for this time.
const PREVIEW_DELAY: Duration = Duration::from_millis(600);

const ACTION_GROUP: &str = "preview";
const ABOVE_ACTION: &str = "above";
const URL_ACTION: &str = "url";

/// What the composer remembers about the preview of the new message.
#[derive(Debug)]
pub(super) struct PreviewSync {
    settings: RefCell<PreviewSettings>,
    debounce: Cell<Debounce>,
    /// The preview that the bar shows.
    shown: RefCell<Option<LinkPreviewData>>,
    /// The addresses of the input, for the menu.
    urls: RefCell<Vec<String>>,
    /// Number of the last request. An older answer is out of date.
    request: Cell<u64>,
    actions: gio::SimpleActionGroup,
}

impl Default for PreviewSync {
    fn default() -> Self {
        Self {
            settings: RefCell::default(),
            debounce: Cell::new(Debounce::new(PREVIEW_DELAY)),
            shown: RefCell::default(),
            urls: RefCell::default(),
            request: Cell::default(),
            actions: gio::SimpleActionGroup::new(),
        }
    }
}

impl TelegraphComposer {
    /// Adds the actions of the preview menu. Call it one time.
    pub(super) fn add_preview_actions(&self) {
        let actions = &self.link_preview.actions;
        let remove = gio::ActionEntry::builder("remove")
            .activate(self.on_preview_action(|composer, _| {
                composer.change_preview(|settings, _| settings.is_disabled = true);
            }))
            .build();
        let toggle_media = gio::ActionEntry::builder("toggle-media")
            .activate(self.on_preview_action(|composer, _| {
                composer.change_preview(|settings, shown| {
                    settings.media = Some(if shown.is_large {
                        PreviewMedia::Small
                    } else {
                        PreviewMedia::Large
                    });
                });
            }))
            .build();
        let above = gio::ActionEntry::builder(ABOVE_ACTION)
            .state(false.to_variant())
            .activate(self.on_preview_action(|composer, _| {
                composer.change_preview(|settings, _| {
                    settings.is_above_text = !settings.is_above_text;
                });
            }))
            .build();
        let url = gio::ActionEntry::builder(URL_ACTION)
            .parameter_type(Some(glib::VariantTy::STRING))
            .state(String::new().to_variant())
            .activate(self.on_preview_action(|composer, parameter| {
                if let Some(url) = parameter.and_then(glib::Variant::get::<String>) {
                    composer.change_preview(|settings, _| settings.url = Some(url));
                }
            }))
            .build();
        actions.add_action_entries([remove, toggle_media, above, url]);
        self.obj().insert_action_group(ACTION_GROUP, Some(actions));
    }

    /// Returns an action handler that holds only a weak reference to the composer.
    fn on_preview_action(
        &self,
        run: impl Fn(&Self, Option<&glib::Variant>) + 'static,
    ) -> impl Fn(&gio::SimpleActionGroup, &gio::SimpleAction, Option<&glib::Variant>) + 'static
    {
        let composer = self.obj().downgrade();
        move |_, _, parameter| {
            if let Some(composer) = composer.upgrade() {
                run(composer.imp(), parameter);
            }
        }
    }

    /// Asks for the preview after the user stops to write.
    pub(super) fn schedule_preview(&self) {
        // An edit keeps the preview options of its message.
        if self.is_editing() {
            return;
        }
        let mut debounce = self.link_preview.debounce.get();
        let delay = debounce.touch(Instant::now());
        self.link_preview.debounce.set(debounce);
        if let Some(delay) = delay {
            self.wait_for_quiet(delay);
        }
    }

    fn wait_for_quiet(&self, delay: Duration) {
        let composer = self.obj().downgrade();
        glib::timeout_add_local_once(delay, move || {
            let Some(composer) = composer.upgrade() else {
                return;
            };
            let imp = composer.imp();
            let mut debounce = imp.link_preview.debounce.get();
            let rest = debounce.expire(Instant::now());
            imp.link_preview.debounce.set(debounce);
            match rest {
                Some(rest) => imp.wait_for_quiet(rest),
                None => imp.load_preview(),
            }
        });
    }

    /// Returns the preview options of a message to the chat. A secret chat has no
    /// preview: Telegram must not see its addresses.
    pub(super) fn preview_settings(&self, chat: &Chat) -> PreviewSettings {
        if chat.chat_type() == ChatType::Secret {
            return PreviewSettings {
                is_disabled: true,
                ..PreviewSettings::default()
            };
        }
        self.link_preview.settings.borrow().clone()
    }

    /// Forgets the preview and the choices of the user.
    pub(super) fn reset_preview(&self) {
        self.link_preview.settings.take();
        self.link_preview.urls.take();
        self.next_request();
        self.show_preview(None);
    }

    /// Gives back the choices of a message that did not go.
    pub(super) fn restore_preview(&self, settings: PreviewSettings) {
        self.link_preview.settings.replace(settings);
    }

    fn next_request(&self) -> u64 {
        let request = self.link_preview.request.get() + 1;
        self.link_preview.request.set(request);
        request
    }

    /// Changes a choice of the user and asks for the preview again.
    fn change_preview(&self, change: impl FnOnce(&mut PreviewSettings, &LinkPreviewData)) {
        let Some(shown) = self.link_preview.shown.borrow().clone() else {
            return;
        };
        change(&mut self.link_preview.settings.borrow_mut(), &shown);
        if self.link_preview.settings.borrow().is_disabled {
            self.next_request();
            self.show_preview(None);
        } else {
            self.load_preview();
        }
    }

    fn load_preview(&self) {
        let Some((session, chat)) = self.bound() else {
            return;
        };
        // Checked after the quiet time: a new document empties the input for a moment.
        if !self.has_text() && !self.is_editing() {
            self.reset_preview();
            return;
        }
        let can_preview = !self.is_editing()
            && chat.can_send() == CanSend::Yes
            && chat.chat_type() != ChatType::Secret;
        if !can_preview {
            return;
        }
        let request = self.next_request();
        let document = self.input.document();
        let client = session.client();
        let composer = self.obj().downgrade();
        glib::spawn_future_local(async move {
            let urls = {
                let (client, document) = (client.clone(), document.clone());
                run_on_runtime(async move { client.input_urls(&document).await }).await
            };
            // A failure only hides the preview: the user did not ask for anything.
            let (Some(composer), Ok(urls)) = (composer.upgrade(), urls) else {
                return;
            };
            let imp = composer.imp();
            if imp.link_preview.request.get() != request {
                return;
            }
            imp.link_preview.settings.borrow_mut().keep_for(&urls);
            let settings = imp.link_preview.settings.borrow().clone();
            let has_preview = !urls.is_empty() && !settings.is_disabled;
            imp.link_preview.urls.replace(urls);
            if !has_preview {
                imp.show_preview(None);
                return;
            }
            let preview =
                run_on_runtime(
                    async move { client.input_link_preview(&document, &settings).await },
                )
                .await;
            if imp.link_preview.request.get() == request {
                imp.show_preview(preview.ok().flatten());
            }
        });
    }

    fn show_preview(&self, preview: Option<LinkPreviewData>) {
        if let Some(preview) = &preview {
            let (title, text) = bar_texts(preview);
            self.preview_bar.show(&title, &text);
            self.preview_bar.set_menu(&self.preview_menu(preview));
        }
        self.link_preview.shown.replace(preview);
        self.refresh_preview_bar();
    }

    pub(super) fn refresh_preview_bar(&self) {
        let has_preview = self.link_preview.shown.borrow().is_some();
        self.preview_bar
            .set_visible(has_preview && !self.is_editing());
    }

    /// Returns the menu of a preview, and sets the state of its actions.
    fn preview_menu(&self, preview: &LinkPreviewData) -> gio::MenuModel {
        let settings = self.link_preview.settings.borrow();
        let urls = self.link_preview.urls.borrow();
        let menu = gio::Menu::new();
        menu.append(Some(&gettext("Remove Preview")), Some("preview.remove"));
        if preview.has_large_media {
            let label = if preview.is_large {
                gettext("Small Media")
            } else {
                gettext("Large Media")
            };
            menu.append(Some(&label), Some("preview.toggle-media"));
        }
        menu.append(Some(&gettext("Show Above Text")), Some("preview.above"));
        if urls.len() > 1 {
            let links = gio::Menu::new();
            for url in urls.iter() {
                // An underscore of an address is not a mnemonic.
                let item = gio::MenuItem::new(Some(&url.replace('_', "__")), None);
                item.set_action_and_target_value(Some("preview.url"), Some(&url.to_variant()));
                links.append_item(&item);
            }
            menu.append_submenu(Some(&gettext("Choose Link")), &links);
        }
        let chosen = settings.url.as_ref().or_else(|| urls.first());
        self.set_action_state(
            URL_ACTION,
            &chosen.cloned().unwrap_or_default().to_variant(),
        );
        self.set_action_state(ABOVE_ACTION, &settings.is_above_text.to_variant());
        menu.upcast()
    }

    fn set_action_state(&self, name: &str, state: &glib::Variant) {
        if let Some(action) = self
            .link_preview
            .actions
            .lookup_action(name)
            .and_downcast::<gio::SimpleAction>()
        {
            action.set_state(state);
        }
    }
}

/// Returns the title and the text of the preview bar.
fn bar_texts(preview: &LinkPreviewData) -> (String, String) {
    let title = if preview.site_name.is_empty() {
        gettext("Link Preview")
    } else {
        preview.site_name.clone()
    };
    let text = [&preview.title, &preview.description, &preview.url]
        .into_iter()
        .find(|text| !text.is_empty())
        .cloned()
        .unwrap_or_default()
        .replace('\n', " ");
    (title, text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_takes_the_first_text_that_the_preview_has() {
        let preview = LinkPreviewData {
            url: "https://a.org".to_owned(),
            description: "one\ntwo".to_owned(),
            ..LinkPreviewData::default()
        };
        assert_eq!(
            bar_texts(&preview),
            ("Link Preview".to_owned(), "one two".to_owned())
        );
    }
}
