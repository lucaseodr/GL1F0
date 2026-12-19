use glifo::{
    i18n::{Language, t},
    scenes::Scene,
};

#[test]
fn language_switch_changes_text_but_never_storage_names() {
    for (lang, library, screen, earth) in [
        (Language::English, "Library", "Display 2", "Earth"),
        (Language::Spanish, "Biblioteca", "Pantalla 2", "Tierra"),
        (Language::Portuguese, "Biblioteca", "Tela 2", "Terra"),
    ] {
        lang.apply();
        assert_eq!(t::library(), library);
        assert_eq!(t::display(2), screen);
        assert_eq!(Scene::Terra.display_name(), earth);
        assert_eq!(Scene::Terra.name(), "Terra");
        assert!(t::media_filter().ends_with("\0\0"));
    }
}
