// SPDX-License-Identifier: GPL-3.0-or-later

//! The `Country` model item, and the country data that `TDLib` gives.

use std::env;

use gtk::glib;
use telegraph_core::tdlib::types::{CountryInfo, PhoneNumberInfo};
use telegraph_core::{Client, Runtime, dial_code, flag_emoji, locale_region};

mod imp {
    use std::cell::{Cell, RefCell};

    use gtk::glib;
    use gtk::glib::prelude::*;
    use gtk::glib::subclass::prelude::*;

    #[derive(Debug, Default, glib::Properties)]
    #[properties(wrapper_type = super::Country)]
    pub struct Country {
        /// Name in the language of the user.
        #[property(get, construct_only)]
        pub name: RefCell<String>,
        #[property(get, construct_only)]
        pub english_name: RefCell<String>,
        /// Two-letter ISO 3166-1 code.
        #[property(get, construct_only)]
        pub iso_code: RefCell<String>,
        /// Calling codes without `+`.
        #[property(get, construct_only)]
        pub calling_codes: RefCell<glib::StrV>,
        /// The country must not show in the list.
        #[property(get, construct_only)]
        pub is_hidden: Cell<bool>,
        /// Text that the search of the country list reads: names and codes.
        #[property(get, construct_only)]
        pub search_text: RefCell<String>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Country {
        const NAME: &'static str = "TelegraphCountry";
        type Type = super::Country;
    }

    #[glib::derived_properties]
    impl ObjectImpl for Country {}
}

glib::wrapper! {
    /// A country with its calling codes.
    pub struct Country(ObjectSubclass<imp::Country>);
}

impl Country {
    /// Returns the flag emoji of the country.
    pub fn flag(&self) -> String {
        flag_emoji(&self.iso_code())
    }

    /// Returns the first calling code as the user reads it, for example `+39`.
    pub fn dial_code(&self) -> String {
        dial_code(&self.first_calling_code())
    }

    /// Returns the first calling code, without `+`. Empty if the country has none.
    pub fn first_calling_code(&self) -> String {
        self.calling_codes()
            .first()
            .map_or_default(ToString::to_string)
    }
}

impl From<CountryInfo> for Country {
    fn from(info: CountryInfo) -> Self {
        let search_text = search_text(&info);
        let calling_codes: glib::StrV = info.calling_codes.into_iter().map(Into::into).collect();
        glib::Object::builder()
            .property("name", info.name)
            .property("english-name", info.english_name)
            .property("iso-code", info.country_code)
            .property("calling-codes", calling_codes)
            .property("is-hidden", info.is_hidden)
            .property("search-text", search_text)
            .build()
    }
}

/// Returns the countries that the list shows. `None` if `TDLib` cannot give them.
pub async fn load_countries(client: Client) -> Option<Vec<Country>> {
    let result = Runtime::global()
        .spawn(async move { client.countries().await })
        .await;
    match result {
        Ok(Ok(countries)) => Some(
            countries
                .into_iter()
                .filter(|country| !country.is_hidden)
                .map(Country::from)
                .collect(),
        ),
        Ok(Err(error)) => {
            tracing::warn!("cannot get the countries: {error}");
            None
        }
        Err(error) => {
            tracing::warn!("countries task failed: {error}");
            None
        }
    }
}

/// Returns the country and the format of a number that starts with `digits`.
pub async fn look_up_number(client: Client, digits: String) -> Option<PhoneNumberInfo> {
    let result = Runtime::global()
        .spawn(async move { client.phone_number_info(&digits).await })
        .await;
    match result {
        Ok(Ok(info)) => Some(info),
        Ok(Err(error)) => {
            tracing::debug!("cannot read the number prefix: {error}");
            None
        }
        Err(error) => {
            tracing::warn!("number info task failed: {error}");
            None
        }
    }
}

/// Returns the country of the system locale, if the list has it.
pub fn default_country(countries: &[Country]) -> Option<&Country> {
    let language_names = glib::language_names();
    env::var("LANG")
        .into_iter()
        .chain(language_names.iter().map(ToString::to_string))
        .filter_map(|locale| locale_region(&locale).map(str::to_owned))
        .find_map(|region| countries.iter().find(|c| c.iso_code() == region))
}

fn search_text(info: &CountryInfo) -> String {
    let codes: Vec<String> = info
        .calling_codes
        .iter()
        .map(|code| dial_code(code))
        .collect();
    format!("{}\n{}\n{}", info.name, info.english_name, codes.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_text_has_names_and_codes() {
        let info = CountryInfo {
            name: "Italia".to_owned(),
            english_name: "Italy".to_owned(),
            calling_codes: vec!["39".to_owned()],
            ..CountryInfo::default()
        };
        assert_eq!(search_text(&info), "Italia\nItaly\n+39");
    }
}
