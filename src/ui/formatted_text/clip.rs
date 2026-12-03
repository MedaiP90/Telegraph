// SPDX-License-Identifier: GPL-3.0-or-later

//! The `TelegraphClip`: cuts its child off at the height that it gets.

use gtk::glib;
use gtk::prelude::*;

glib::wrapper! {
    /// Gives its child the full height, and shows and picks only the part that fits.
    pub struct Clip(ObjectSubclass<imp::Clip>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Clip {
    /// Creates the widget for the child.
    pub fn new(child: &impl IsA<gtk::Widget>) -> Self {
        let clip: Self = glib::Object::new();
        child.set_parent(&clip);
        clip
    }
}

mod imp {
    use gtk::glib;
    use gtk::prelude::*;
    use gtk::subclass::prelude::*;

    #[derive(Debug, Default)]
    pub struct Clip;

    #[glib::object_subclass]
    impl ObjectSubclass for Clip {
        const NAME: &'static str = "TelegraphClip";
        type Type = super::Clip;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Clip {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_overflow(gtk::Overflow::Hidden);
        }

        fn dispose(&self) {
            if let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for Clip {
        fn request_mode(&self) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(&self, orientation: gtk::Orientation, for_size: i32) -> (i32, i32, i32, i32) {
            let Some(child) = self.obj().first_child() else {
                return (0, 0, -1, -1);
            };
            let (minimum, natural, ..) = child.measure(orientation, for_size);
            // Any height is enough: the rest is cut off.
            if orientation == gtk::Orientation::Vertical {
                (0, natural, -1, -1)
            } else {
                (minimum, natural, -1, -1)
            }
        }

        fn size_allocate(&self, width: i32, height: i32, _baseline: i32) {
            let Some(child) = self.obj().first_child() else {
                return;
            };
            let (_, full, ..) = child.measure(gtk::Orientation::Vertical, width);
            child.size_allocate(&gtk::Allocation::new(0, 0, width, full.max(height)), -1);
        }
    }
}
