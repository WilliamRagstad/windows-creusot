//! Application-defined providers must independently establish a stable policy.
use crate::uiautomation::{policy, requires_com};
use creusot_std::prelude::*;
use windows::UI::UIAutomation::Core::ICoreAutomationConnectionBoundObjectProvider;

extern_spec! {
    impl ICoreAutomationConnectionBoundObjectProvider {
        #[requires(policy(*self) != None)]
        #[ensures(requires_com(policy(*self)) == Some(result))]
        fn IsComThreadingRequired(&self) -> bool;
    }
}
