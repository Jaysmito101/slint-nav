use crate::{callback_struct, define_service, slint_bridge};

#[derive(convert_enum::From, Clone, Debug)]
pub enum NavURI {
    #[convert_enum(optout)]
    Home, // no payload
    Sample1(crate::viewmodels::Sample1Payload), // payload defined in rust
    Sample2(slint_bridge::Sample2Payload),      // payload defined in slint
}

impl NavURI {
    pub fn id(&self) -> slint_bridge::NavPage {
        match self {
            NavURI::Home => slint_bridge::NavPage::HomePage,
            NavURI::Sample1(_) => slint_bridge::NavPage::SamplePage1,
            NavURI::Sample2(_) => slint_bridge::NavPage::SamplePage2,
        }
    }
}

// this can totally be a trait with default impls
// but just to keep the syntax similar to the slint
// i am using a struct here
callback_struct! {
    NavEventHandlers {
        on_navigate: Fn(&NavURI, &slint_bridge::AppWindow),
        on_leave: Fn(&NavURI, &slint_bridge::AppWindow),
        on_enter: Fn(&NavURI, &slint_bridge::AppWindow),
        on_self_change: Fn(&NavURI, &slint_bridge::AppWindow),
        allow_navigate: Fn(&NavURI, &slint_bridge::AppWindow) -> bool,
    }
}

define_service! {
    NavService {
        NavigateTo(uri: NavURI) -> bool,
        GetCurrentURI() -> NavURI,
        Back() -> bool,
        Forward() -> bool,
        Register(page: slint_bridge::NavPage, handlers: NavEventHandlers) -> (),
    }
}
