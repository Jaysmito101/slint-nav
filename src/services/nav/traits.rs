use super::types::NavURI;
use crate::slint_bridge::AppWindow;
use slint::Weak;

pub trait NavEventHandler {
    fn on_navigate(&self, _target_uri: &NavURI, _ui: &AppWindow) {}
    fn on_leave(&self, _current_uri: &NavURI, _ui: &AppWindow) {}
    fn on_enter(&self, _target_uri: &NavURI, _ui: &AppWindow) {}
    fn on_self_change(&self, _target_uri: &NavURI, _ui: &AppWindow) {}
    fn allow_navigate(&self, _target_uri: &NavURI, _ui: &AppWindow) -> bool {
        true
    }
    fn ui(&self) -> Weak<AppWindow>;
}
