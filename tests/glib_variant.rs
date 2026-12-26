#![cfg(target_os = "linux")]

use gtk::glib::variant::ToVariant;

#[test]
fn borrowed_variant_strings_survive_forward_and_reverse_iteration() {
    let array = ["first", "", "日本語", "last"].to_variant();
    let strings = || array.array_iter_str().unwrap();
    assert_eq!(strings().next(), Some("first"));
    assert_eq!(strings().nth(1), Some(""));
    assert_eq!(strings().next_back(), Some("last"));
    assert_eq!(strings().nth_back(1), Some("日本語"));
    assert_eq!(strings().last(), Some("last"));
    assert_eq!(
        strings().collect::<Vec<_>>(),
        ["first", "", "日本語", "last"]
    );
}
