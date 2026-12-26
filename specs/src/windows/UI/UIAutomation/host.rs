//! The element's provider and a connection's provider each have their own
//! host observation. The client must establish any relationship between them.
use crate::uiautomation::{connection_host, element_host, remote};
use creusot_std::prelude::*;
use windows::UI::UIAutomation::{AutomationConnection, AutomationElement};

extern_spec! {
    impl AutomationConnection {
        #[requires(connection_host(*self) != None)]
        #[ensures(remote(connection_host(*self)) == Some(result))]
        fn IsRemoteSystem(&self) -> bool;
    }
    impl AutomationElement {
        #[requires(element_host(*self) != None)]
        #[ensures(remote(element_host(*self)) == Some(result))]
        fn IsRemoteSystem(&self) -> bool;
    }
}
