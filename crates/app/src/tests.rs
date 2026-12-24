use crate::menu::{Lang, menus};

#[test]
fn every_menu_label_is_translated() {
    let es = senalero_core::i18n::parse_po(senalero_core::i18n::ES);
    for (title, entries) in menus() {
        assert!(es.contains_key(title), "{title}");
        for (label, ..) in entries.into_iter().flatten() {
            assert!(es.contains_key(label), "{label}");
        }
    }
}

#[test]
fn spanish_rules() {
    let es = Lang::new(true);
    assert_eq!(es.t("New Document"), "Documento nuevo");
    assert_eq!(es.t("Zoom to 100%"), "Zum al 100\u{a0}%");
    assert_eq!(es.t("Show Grid"), "Mostrar la retícula");
    assert_eq!((es.t("Width"), es.t("Height")), ("Anchura".into(), "Altura".into()));
    assert_eq!(es.t("Bold"), "Negrita");
}
