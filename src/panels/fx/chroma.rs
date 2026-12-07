use crate::panels::build::*;

pub fn panel() -> Option<Panel> {
    Some(Panel::new(hstack([
        knob(1, "Key").p(1),
        knob(2, "Scale").p(2),
        knob(3, "Correction").p(3),
        knob(4, "Mix").p(4),
    ])))
}
