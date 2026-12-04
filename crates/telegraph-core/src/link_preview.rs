// SPDX-License-Identifier: GPL-3.0-or-later

//! Link previews: what a card shows, what the composer asks `TDLib` to send, and when
//! it asks for a preview.

use std::time::{Duration, Instant};

use tdlib_rs::{enums, functions, types};

use crate::client::Client;
use crate::composer_document::ComposerDocument;
use crate::error::{Error, Result};
use crate::summary::{Summary, visible_text};

/// `TDLib` error code of a text that has no preview.
const NOT_FOUND: i32 = 404;

/// A large photo of a card has at least this width, if the photo has such a size.
const LARGE_PHOTO_WIDTH: i32 = 320;

/// A small photo of a card has at least this width.
const SMALL_PHOTO_WIDTH: i32 = 90;

/// All that a link preview card shows.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "independent facts")]
pub struct LinkPreviewData {
    /// The address that the card opens.
    pub url: String,
    /// Name of the site. Can be empty.
    pub site_name: String,
    /// Title of the page. Can be empty.
    pub title: String,
    /// Description without formats. Can be empty.
    pub description: String,
    /// File ID of the photo in the size that fits the card. 0 for none.
    pub photo: i32,
    /// The type of a media that the card cannot play.
    pub media: Option<Summary>,
    /// The card shows the photo large, below the text.
    pub is_large: bool,
    /// The media can be large or small.
    pub has_large_media: bool,
    /// The card goes above the text of the message.
    pub is_above_text: bool,
    /// The address can open without a question.
    pub skips_confirmation: bool,
}

impl From<&types::LinkPreview> for LinkPreviewData {
    fn from(preview: &types::LinkPreview) -> Self {
        let width = if preview.show_large_media {
            LARGE_PHOTO_WIDTH
        } else {
            SMALL_PHOTO_WIDTH
        };
        let (picture, media) = media_of(&preview.r#type);
        Self {
            url: preview.url.clone(),
            site_name: preview.site_name.clone(),
            title: preview.title.clone(),
            description: visible_text(&preview.description),
            photo: picture.map_or(0, |picture| picture.file_id(width)),
            media,
            is_large: preview.show_large_media,
            has_large_media: preview.has_large_media,
            is_above_text: preview.show_above_text,
            skips_confirmation: preview.skip_confirmation,
        }
    }
}

impl LinkPreviewData {
    /// Tells if the user must confirm before the address opens: the text of the message
    /// does not show it.
    #[must_use]
    pub fn needs_confirmation(&self, text: &types::FormattedText) -> bool {
        let shown = comparable_url(&self.url);
        let is_visible = text.entities.iter().any(|entity| {
            matches!(entity.r#type, enums::TextEntityType::Url)
                && comparable_url(entity_text(&text.text, entity)) == shown
        });
        !self.skips_confirmation && !is_visible
    }
}

/// The picture of a preview, before the choice of its size.
enum Picture<'a> {
    Sizes(&'a [types::PhotoSize]),
    Thumbnail(&'a types::Thumbnail),
}

impl Picture<'_> {
    /// Returns the smallest size that is at least `width` wide, or the largest one.
    fn file_id(&self, width: i32) -> i32 {
        match self {
            Self::Sizes(sizes) => sizes
                .iter()
                .filter(|size| size.width >= width)
                .min_by_key(|size| size.width)
                .or_else(|| sizes.iter().max_by_key(|size| size.width))
                .map_or(0, |size| size.photo.id),
            Self::Thumbnail(thumbnail) => thumbnail.file.id,
        }
    }
}

fn photo(photo: &types::Photo) -> Picture<'_> {
    Picture::Sizes(&photo.sizes)
}

/// The picture of a preview, and the type of a media that has no player yet.
type Media<'a> = (Option<Picture<'a>>, Option<Summary>);

// TODO(M5): play the media in the card.
fn media_of(kind: &enums::LinkPreviewType) -> Media<'_> {
    moving_media(kind)
        .or_else(|| audio_media(kind))
        .or_else(|| file_media(kind))
        .unwrap_or_else(|| (page_picture(kind), None))
}

/// Returns the media of a video or an animation. `None` for the other types.
fn moving_media(kind: &enums::LinkPreviewType) -> Option<Media<'_>> {
    use enums::LinkPreviewType as Kind;

    let video = || {
        Some(Summary::Video {
            caption: String::new(),
        })
    };
    Some(match kind {
        Kind::Video(data) => {
            let frame = thumbnail(data.video.thumbnail.as_ref());
            (data.cover.as_ref().map(photo).or(frame), video())
        }
        Kind::Album(data) => match data.media.first()? {
            enums::LinkPreviewAlbumMedia::Video(first) => {
                (thumbnail(first.video.thumbnail.as_ref()), video())
            }
            enums::LinkPreviewAlbumMedia::Photo(_) => return None,
        },
        Kind::EmbeddedVideoPlayer(data) => (data.thumbnail.as_ref().map(photo), video()),
        Kind::ExternalVideo(_) => (None, video()),
        Kind::Animation(data) => (
            thumbnail(data.animation.thumbnail.as_ref()),
            Some(Summary::Animation),
        ),
        Kind::EmbeddedAnimationPlayer(data) => {
            (data.thumbnail.as_ref().map(photo), Some(Summary::Animation))
        }
        Kind::VideoNote(data) => (
            thumbnail(data.video_note.thumbnail.as_ref()),
            Some(Summary::VideoNote),
        ),
        _ => return None,
    })
}

/// Returns the media of a sound. `None` for the other types.
fn audio_media(kind: &enums::LinkPreviewType) -> Option<Media<'_>> {
    use enums::LinkPreviewType as Kind;

    let audio = |title: &str| {
        Some(Summary::Audio {
            title: title.to_owned(),
        })
    };
    Some(match kind {
        Kind::Audio(data) => (None, audio(&data.audio.title)),
        Kind::EmbeddedAudioPlayer(data) => (data.thumbnail.as_ref().map(photo), audio("")),
        Kind::ExternalAudio(_) => (None, audio("")),
        Kind::VoiceNote(_) => (None, Some(Summary::Voice)),
        _ => return None,
    })
}

/// Returns the media of a file or a sticker. `None` for the other types.
fn file_media(kind: &enums::LinkPreviewType) -> Option<Media<'_>> {
    use enums::LinkPreviewType as Kind;

    Some(match kind {
        Kind::Document(data) => (
            thumbnail(data.document.thumbnail.as_ref()),
            Some(Summary::Document {
                name: data.document.file_name.clone(),
            }),
        ),
        Kind::Sticker(data) => (
            thumbnail(data.sticker.thumbnail.as_ref()),
            Some(Summary::Sticker {
                emoji: data.sticker.emoji.clone(),
            }),
        ),
        _ => return None,
    })
}

/// Returns the picture of a type without media. Some types have only text.
fn page_picture(kind: &enums::LinkPreviewType) -> Option<Picture<'_>> {
    use enums::LinkPreviewType as Kind;

    match kind {
        Kind::Photo(data) => Some(photo(&data.photo)),
        Kind::Article(data) => data.photo.as_ref().map(photo),
        Kind::App(data) => Some(photo(&data.photo)),
        Kind::WebApp(data) => data.photo.as_ref().map(photo),
        Kind::Album(data) => match data.media.first()? {
            enums::LinkPreviewAlbumMedia::Photo(first) => Some(photo(&first.photo)),
            enums::LinkPreviewAlbumMedia::Video(_) => None,
        },
        Kind::User(data) => chat_photo(data.photo.as_ref()),
        Kind::Chat(data) => chat_photo(data.photo.as_ref()),
        Kind::ChannelBoost(data) => chat_photo(data.photo.as_ref()),
        Kind::SupergroupBoost(data) => chat_photo(data.photo.as_ref()),
        Kind::VideoChat(data) => chat_photo(data.photo.as_ref()),
        Kind::DirectMessagesChat(data) => chat_photo(data.photo.as_ref()),
        _ => None,
    }
}

fn thumbnail(thumbnail: Option<&types::Thumbnail>) -> Option<Picture<'_>> {
    thumbnail.map(Picture::Thumbnail)
}

fn chat_photo(photo: Option<&types::ChatPhoto>) -> Option<Picture<'_>> {
    photo.map(|photo| Picture::Sizes(&photo.sizes))
}

/// The size of the media that the user asks for.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PreviewMedia {
    /// A small photo beside the text.
    Small,
    /// A large photo below the text.
    Large,
}

/// What the user chose for the preview of a new message.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PreviewSettings {
    /// The message goes without a preview.
    pub is_disabled: bool,
    /// The chosen address. `None` for the first address of the text.
    pub url: Option<String>,
    /// The chosen media size. `None` for the size that Telegram chooses.
    pub media: Option<PreviewMedia>,
    /// The card goes above the text.
    pub is_above_text: bool,
}

impl PreviewSettings {
    /// Returns the options of a message. `None` if the user changed nothing.
    #[must_use]
    pub fn to_options(&self) -> Option<types::LinkPreviewOptions> {
        (*self != Self::default()).then(|| types::LinkPreviewOptions {
            is_disabled: self.is_disabled,
            url: self.url.clone().unwrap_or_default(),
            force_small_media: self.media == Some(PreviewMedia::Small),
            force_large_media: self.media == Some(PreviewMedia::Large),
            show_above_text: self.is_above_text,
        })
    }

    /// Drops the choices that do not fit the addresses of the text now. A text without
    /// addresses starts again.
    pub fn keep_for(&mut self, urls: &[String]) {
        if urls.is_empty() {
            *self = Self::default();
        } else if self.url.as_ref().is_some_and(|url| !urls.contains(url)) {
            self.url = None;
        }
    }
}

/// Returns the web addresses of a text, in their order and without repeats.
#[must_use]
pub fn link_urls(text: &str, entities: &[types::TextEntity]) -> Vec<String> {
    let mut sorted: Vec<_> = entities.iter().collect();
    sorted.sort_by_key(|entity| entity.offset);
    let mut urls: Vec<String> = Vec::new();
    for entity in sorted {
        let url = match &entity.r#type {
            enums::TextEntityType::Url => entity_text(text, entity),
            enums::TextEntityType::TextUrl(link) => &link.url,
            _ => continue,
        };
        if !url.is_empty() && !urls.iter().any(|known| known == url) {
            urls.push(url.to_owned());
        }
    }
    urls
}

/// Returns the part of the text that an entity covers. The entity counts UTF-16 units.
fn entity_text<'text>(text: &'text str, entity: &types::TextEntity) -> &'text str {
    let byte_of = |units: i32| {
        let mut passed = 0;
        for (index, character) in text.char_indices() {
            if passed >= units {
                return index;
            }
            passed += i32::from(character.len_utf16() == 2) + 1;
        }
        text.len()
    };
    let start = byte_of(entity.offset);
    let end = byte_of(entity.offset.saturating_add(entity.length));
    text.get(start..end).unwrap_or_default()
}

/// Makes two forms of one address equal: with or without `https://` and a last slash.
fn comparable_url(url: &str) -> &str {
    let url = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    url.strip_suffix('/').unwrap_or(url)
}

/// Waits until the changes stop for some time.
#[derive(Copy, Clone, Debug)]
pub struct Debounce {
    delay: Duration,
    due: Option<Instant>,
}

impl Debounce {
    /// Creates a debounce with the quiet time that it waits for.
    #[must_use]
    pub fn new(delay: Duration) -> Self {
        Self { delay, due: None }
    }

    /// Records a change. Returns the time to wait if no wait runs now.
    pub fn touch(&mut self, now: Instant) -> Option<Duration> {
        let was_idle = self.due.replace(now + self.delay).is_none();
        was_idle.then_some(self.delay)
    }

    /// Ends a wait. Returns the rest of the time if a change came during the wait.
    pub fn expire(&mut self, now: Instant) -> Option<Duration> {
        let rest = self.due?.saturating_duration_since(now);
        if rest.is_zero() {
            self.due = None;
            return None;
        }
        Some(rest)
    }
}

impl Client {
    /// Returns the web addresses that `TDLib` finds in the input.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the text.
    pub async fn input_urls(&self, document: &ComposerDocument) -> Result<Vec<String>> {
        let text = self.outgoing_text(document).await?;
        let enums::TextEntities::TextEntities(found) =
            functions::get_text_entities(text.text.clone(), self.id()).await?;
        let mut entities = found.entities;
        entities.extend(text.entities);
        Ok(link_urls(&text.text, &entities))
    }

    /// Returns the preview that a message with the input gets. `None` if there is none.
    ///
    /// # Errors
    ///
    /// Returns an error if `TDLib` rejects the request.
    pub async fn input_link_preview(
        &self,
        document: &ComposerDocument,
        settings: &PreviewSettings,
    ) -> Result<Option<LinkPreviewData>> {
        let text = self.outgoing_text(document).await?;
        match functions::get_link_preview(text, settings.to_options(), self.id()).await {
            Ok(enums::LinkPreview::LinkPreview(preview)) => Ok(Some((&preview).into())),
            Err(error) if error.code == NOT_FOUND => Ok(None),
            Err(error) => Err(Error::from(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(offset: i32, length: i32, r#type: enums::TextEntityType) -> types::TextEntity {
        types::TextEntity {
            offset,
            length,
            r#type,
        }
    }

    fn url_entity(offset: i32, length: i32) -> types::TextEntity {
        entity(offset, length, enums::TextEntityType::Url)
    }

    #[test]
    fn settings_without_a_choice_give_no_options() {
        assert_eq!(PreviewSettings::default().to_options(), None);
    }

    #[test]
    fn settings_give_their_options() {
        let settings = PreviewSettings {
            is_disabled: false,
            url: Some("a.org".to_owned()),
            media: Some(PreviewMedia::Large),
            is_above_text: true,
        };
        assert_eq!(
            settings.to_options(),
            Some(types::LinkPreviewOptions {
                is_disabled: false,
                url: "a.org".to_owned(),
                force_small_media: false,
                force_large_media: true,
                show_above_text: true,
            })
        );
        let removed = PreviewSettings {
            is_disabled: true,
            ..PreviewSettings::default()
        };
        assert!(removed.to_options().unwrap().is_disabled);
    }

    #[test]
    fn settings_drop_an_address_that_left_the_text() {
        let mut settings = PreviewSettings {
            is_disabled: true,
            url: Some("a.org".to_owned()),
            ..PreviewSettings::default()
        };
        settings.keep_for(&["b.org".to_owned()]);
        assert_eq!(
            (settings.url.as_deref(), settings.is_disabled),
            (None, true)
        );
        settings.keep_for(&[]);
        assert_eq!(settings, PreviewSettings::default());
    }

    #[test]
    fn urls_come_in_text_order_without_repeats() {
        let hidden = enums::TextEntityType::TextUrl(types::TextEntityTypeTextUrl {
            url: "https://hidden.org".to_owned(),
        });
        // The emoji has two units.
        let text = "😀 a.org here a.org";
        let entities = [
            url_entity(14, 5),
            entity(9, 4, hidden),
            url_entity(3, 5),
            entity(0, 2, enums::TextEntityType::Bold),
        ];
        assert_eq!(link_urls(text, &entities), ["a.org", "https://hidden.org"]);
    }

    #[test]
    fn only_a_hidden_address_needs_a_confirmation() {
        let text = types::FormattedText {
            text: "see a.org".to_owned(),
            entities: vec![url_entity(4, 5)],
        };
        let mut preview = LinkPreviewData {
            url: "https://a.org/".to_owned(),
            ..LinkPreviewData::default()
        };
        assert!(!preview.needs_confirmation(&text));
        preview.url = "https://other.org".to_owned();
        assert!(preview.needs_confirmation(&text));
        preview.skips_confirmation = true;
        assert!(!preview.needs_confirmation(&text));
    }

    #[test]
    fn a_picture_takes_the_smallest_size_that_is_wide_enough() {
        let size = |id, width| types::PhotoSize {
            width,
            photo: types::File {
                id,
                ..types::File::default()
            },
            ..types::PhotoSize::default()
        };
        let sizes = [size(1, 90), size(2, 320), size(3, 800)];
        let picture = Picture::Sizes(&sizes);
        assert_eq!(picture.file_id(320), 2);
        assert_eq!(picture.file_id(1000), 3);
        assert_eq!(Picture::Sizes(&[]).file_id(90), 0);
    }

    #[test]
    fn a_debounce_waits_for_a_quiet_time() {
        let delay = Duration::from_millis(600);
        let start = Instant::now();
        let at = |millis| start + Duration::from_millis(millis);
        let mut debounce = Debounce::new(delay);
        assert_eq!(debounce.touch(at(0)), Some(delay));
        // A change during the wait starts no second wait.
        assert_eq!(debounce.touch(at(400)), None);
        assert_eq!(debounce.expire(at(600)), Some(Duration::from_millis(400)));
        assert_eq!(debounce.expire(at(1000)), None);
        assert_eq!(debounce.touch(at(2000)), Some(delay));
    }
}
