use dashmap::DashMap;
use slint::{ComponentHandle, Weak};

use crate::slint_bridge::{self, AppWindow};

use super::nav_types::{NavEventHandlers, NavURI};

enum NavDirection {
    Forward,
    Back,
    GoForward,
}

pub(super) struct NavServiceContext {
    current_uri: NavURI,
    history_back: Vec<NavURI>,
    history_forward: Vec<NavURI>,
    handlers: DashMap<i32, NavEventHandlers>,
    ui: Weak<AppWindow>,
}

impl NavServiceContext {
    pub(super) fn new(ui: Weak<AppWindow>) -> Self {
        Self {
            current_uri: NavURI::Home,
            history_back: Vec::new(),
            history_forward: Vec::new(),
            handlers: DashMap::new(),
            ui,
        }
    }

    pub(super) fn register_handlers(
        &mut self,
        page: slint_bridge::NavPage,
        handlers: NavEventHandlers,
    ) {
        self.handlers.insert(page as i32, handlers);
    }

    fn with_handlers<F, R>(&self, page: slint_bridge::NavPage, f: F) -> Option<R>
    where
        F: FnOnce(&NavEventHandlers) -> R,
    {
        self.handlers.get(&(page as i32)).map(|h| f(h.value()))
    }

    pub(super) fn current_uri(&self) -> NavURI {
        self.current_uri.clone()
    }

    pub(super) fn navigate_to(&mut self, uri: NavURI) -> bool {
        self.navigate_internal(uri, NavDirection::Forward)
    }

    fn navigate_internal(&mut self, uri: NavURI, direction: NavDirection) -> bool {
        println!("Current URI: {:?}, Target URI: {:?}", self.current_uri, uri);
        let Some(ui) = self.ui.upgrade() else {
            eprintln!("NavService: UI not available for navigation");
            return false;
        };

        if self.current_uri.id() == uri.id() {
            self.with_handlers(uri.id(), |handlers| {
                if let Some(on_self_change) = &handlers.on_self_change {
                    on_self_change(&uri, &ui);
                }
            });
            self.current_uri = uri;
            return true;
        }

        let allowed = self
            .with_handlers(self.current_uri.id(), |handlers| {
                if let Some(allow_navigate) = &handlers.allow_navigate {
                    allow_navigate(&uri, &ui)
                } else {
                    true
                }
            })
            .unwrap_or(true);

        if !allowed {
            return false;
        }

        self.with_handlers(uri.id(), |handlers| {
            if let Some(on_navigate) = &handlers.on_navigate {
                on_navigate(&uri, &ui);
            }
        });

        self.with_handlers(self.current_uri.id(), |handlers| {
            if let Some(on_leave) = &handlers.on_leave {
                on_leave(&self.current_uri, &ui);
            }
        });

        match direction {
            NavDirection::Forward => {
                self.history_back.push(self.current_uri.clone());
                self.history_forward.clear();
            }
            NavDirection::Back => {
                self.history_forward.push(self.current_uri.clone());
            }
            NavDirection::GoForward => {
                self.history_back.push(self.current_uri.clone());
            }
        }

        self.current_uri = uri.clone();

        ui.global::<slint_bridge::NavStore>()
            .set_current_page(uri.id());

        self.with_handlers(uri.id(), |handlers| {
            if let Some(on_enter) = &handlers.on_enter {
                on_enter(&uri, &ui);
            }
        });

        true
    }

    pub(super) fn back(&mut self) -> bool {
        let Some(previous_uri) = self.history_back.pop() else {
            return false;
        };

        if !self.navigate_internal(previous_uri.clone(), NavDirection::Back) {
            self.history_back.push(previous_uri);
            return false;
        }

        true
    }

    pub(super) fn forward(&mut self) -> bool {
        let Some(next_uri) = self.history_forward.pop() else {
            return false;
        };

        if !self.navigate_internal(next_uri.clone(), NavDirection::GoForward) {
            self.history_forward.push(next_uri);
            return false;
        }

        true
    }
}
