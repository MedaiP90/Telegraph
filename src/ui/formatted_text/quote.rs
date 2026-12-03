// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphQuote`: a block quote that can show only its first lines.

use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::{glib, pango};

use super::clip::Clip;

/// Lines of an expandable quote while it is collapsed.
const COLLAPSED_LINES: i32 = 3;

glib::wrapper! {
    /// Shows the blocks of a quote. An expandable quote that is higher than a few lines
    /// shows a button to expand it.
    pub struct Quote(ObjectSubclass<imp::Quote>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Quote {
    /// Creates a quote that always shows all of its content.
    pub fn new(content: &gtk::Box) -> Self {
        let quote: Self = glib::Object::new();
        content.set_parent(&quote);
        quote
    }

    /// Creates a collapsed quote. `on_user_toggle` gets the new state when the user changes
    /// it.
    pub fn expandable(content: &gtk::Box, on_user_toggle: impl Fn(&Self, bool) + 'static) -> Self {
        let quote: Self = glib::Object::new();
        Clip::new(content).set_parent(&quote);
        let button = gtk::ToggleButton::builder()
            .halign(gtk::Align::Start)
            .css_classes(["flat", "caption"])
            .build();
        button.set_parent(&quote);
        button.connect_toggled(glib::clone!(
            #[weak]
            quote,
            move |_| quote.apply_state()
        ));
        // Only the user clicks: `set_expanded` does not come here.
        button.connect_clicked(glib::clone!(
            #[weak]
            quote,
            move |button| on_user_toggle(&quote, button.is_active())
        ));
        quote.imp().button.replace(Some(button));
        quote.apply_state();
        quote
    }

    /// Shows all of an expandable quote, or only its first lines.
    pub fn set_expanded(&self, expanded: bool) {
        if let Some(button) = self.imp().button.borrow().clone() {
            button.set_active(expanded);
        }
    }

    fn apply_state(&self) {
        let Some(button) = self.imp().button.borrow().clone() else {
            return;
        };
        button.set_label(&if button.is_active() {
            gettext("Show Less")
        } else {
            gettext("Show More")
        });
        self.queue_resize();
    }
}

/// Returns the height of the collapsed lines in the font of the widget.
fn collapsed_height(widget: &impl IsA<gtk::Widget>) -> i32 {
    let (_, line) = widget.create_pango_layout(Some("x")).size();
    COLLAPSED_LINES * line / pango::SCALE
}

mod imp {
    use std::cell::RefCell;

    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    use super::{COLLAPSED_LINES, collapsed_height};

    /// The heights of an expandable quote at one width.
    struct Heights {
        content: i32,
        /// `None` if the content fits and needs no button.
        button: Option<i32>,
    }

    #[derive(Debug, Default)]
    pub struct Quote {
        /// Only an expandable quote has it.
        pub(super) button: RefCell<Option<gtk::ToggleButton>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Quote {
        const NAME: &'static str = "TelegraphQuote";
        type Type = super::Quote;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Quote {
        fn dispose(&self) {
            while let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl Quote {
        fn heights(&self, content: &gtk::Widget, width: i32) -> Heights {
            let (_, full, ..) = content.measure(gtk::Orientation::Vertical, width);
            let Some(button) = self.button.borrow().clone() else {
                return Heights {
                    content: full,
                    button: None,
                };
            };
            let limit = collapsed_height(&*self.obj());
            // Half a line of slack: a button that shows almost nothing more is noise.
            if full <= limit + limit / (2 * COLLAPSED_LINES) {
                return Heights {
                    content: full,
                    button: None,
                };
            }
            let is_expanded = button.is_active();
            Heights {
                content: if is_expanded { full } else { limit },
                button: Some(button.measure(gtk::Orientation::Vertical, -1).1),
            }
        }
    }

    impl WidgetImpl for Quote {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(content) = self.obj().first_child() else {
                return (0, 0, -1, -1);
            };
            if orientation == gtk::Orientation::Horizontal {
                let (mut minimum, mut natural, ..) = content.measure(orientation, -1);
                if let Some(button) = self.button.borrow().as_ref() {
                    let (button_minimum, button_natural, ..) = button.measure(orientation, -1);
                    minimum = minimum.max(button_minimum);
                    natural = natural.max(button_natural);
                }
                return (minimum, natural, -1, -1);
            }
            let heights = self.heights(&content, for_size);
            let height = heights.content + heights.button.unwrap_or_default();
            (height, height, -1, -1)
        }

        fn size_allocate(&self, width: i32, _height: i32, _baseline: i32) {
            let Some(content) = self.obj().first_child() else {
                return;
            };
            let heights = self.heights(&content, width);
            content.size_allocate(&gtk::Allocation::new(0, 0, width, heights.content), -1);
            // A link below the visible lines must not get the keyboard focus.
            let is_clipped = self
                .button
                .borrow()
                .as_ref()
                .is_some_and(|button| heights.button.is_some() && !button.is_active());
            content.set_can_focus(!is_clipped);
            let Some(button) = self.button.borrow().clone() else {
                return;
            };
            button.set_child_visible(heights.button.is_some());
            if let Some(height) = heights.button {
                let (_, natural, ..) = button.measure(gtk::Orientation::Horizontal, -1);
                let button_width = natural.min(width);
                let x = if self.obj().direction() == gtk::TextDirection::Rtl {
                    width - button_width
                } else {
                    0
                };
                let place = gtk::Allocation::new(x, heights.content, button_width, height);
                button.size_allocate(&place, -1);
            }
        }
    }
}
