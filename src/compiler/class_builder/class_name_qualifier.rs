use lazy_static::lazy_static;

const FORWARD_SLASH: &str = "/";

lazy_static! {
    // TODO: This is incomplete
    static ref JAVA_LANG_TYPES: Vec<&'static str> = vec![
        "String",
    ];
}

pub(super) fn fully_resolve(name: &str) -> Option<String> {
    if name.contains('.') {
        return Some(name.replace('.', FORWARD_SLASH));
    }

    if JAVA_LANG_TYPES.contains(&name) {
        return Some(format!("java/lang/{:}", name));
    }

    None
}
