//! The words the HexCore demo opens with. The server puts them in the page and
//! the demo picks up from there, so both read them from here.

pub const OPENING: &str = "The robot has three fixes. It says they're all perfect. Test them.";

/// Each button's name and label.
pub const ACTIONS: [(&str, &str); 4] = [
    ("fix-one", "Test fix 1"),
    ("fix-two", "Test fix 2"),
    ("fix-three", "Test fix 3"),
    ("change-code", "Change the code afterwards"),
];
