//! Observations of a live, conforming UI Automation provider.
//!
//! Some is a client obligation. The property must be stable for this
//! interface lifetime, and the getter must return S_OK with a valid Boolean.
//! An absent, disconnected, mutable or untrusted provider gives no witness.
//! See docs/winrt-values.md for Microsoft's definitions and scope.
use creusot_std::prelude::*;
use windows::UI::UIAutomation::{
    AutomationConnection, AutomationElement, Core::ICoreAutomationConnectionBoundObjectProvider,
};

/// Containers count as remote, even on the user's own machine.
pub enum Host {
    LocalNative,
    Container,
    Network,
}

/// The introducing apartment evaluates the remote operation which
/// first introduces the connection-bound object.
pub enum Threading {
    NoComRequirement,
    IntroducingApartment,
}

#[logic(opaque)]
pub fn connection_host(_connection: AutomationConnection) -> Option<Host> {
    dead
}

#[logic(opaque)]
pub fn element_host(_element: AutomationElement) -> Option<Host> {
    dead
}

#[logic(opaque)]
pub fn policy(_provider: ICoreAutomationConnectionBoundObjectProvider) -> Option<Threading> {
    dead
}

#[logic(open)]
pub fn remote(host: Option<Host>) -> Option<bool> {
    pearlite! {
        match host {
            Some(Host::LocalNative) => Some(false),
            Some(Host::Container) => Some(true),
            Some(Host::Network) => Some(true),
            None => None,
        }
    }
}

#[logic(open)]
pub fn requires_com(threading: Option<Threading>) -> Option<bool> {
    pearlite! {
        match threading {
            Some(Threading::NoComRequirement) => Some(false),
            Some(Threading::IntroducingApartment) => Some(true),
            None => None,
        }
    }
}
