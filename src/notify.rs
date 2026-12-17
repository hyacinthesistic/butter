//! A desktop notification that closes itself.

use gtk::gio::prelude::*;
use gtk::{gio, glib};

const BUS: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

/// Shows a critical-urgency notification (Plasma lets those through Do Not
/// Disturb) and closes it after five seconds.
pub async fn show_for_five_seconds(title: &str, body: &str) -> anyhow::Result<()> {
    let bus = gio::bus_get_future(gio::BusType::Session).await?;
    let hints = glib::VariantDict::new(None);
    hints.insert("urgency", 2u8);
    let reply = bus
        .call_future(
            Some(BUS),
            PATH,
            BUS,
            "Notify",
            Some(&glib::Variant::tuple_from_iter([
                "Butter".to_variant(),
                0u32.to_variant(),
                crate::config::APP_ID.to_variant(),
                title.to_variant(),
                body.to_variant(),
                Vec::<String>::new().to_variant(),
                hints.end(),
                5000i32.to_variant(),
            ])),
            Some(glib::VariantTy::new("(u)").expect("a valid type")),
            gio::DBusCallFlags::NONE,
            -1,
        )
        .await?;
    let id = reply.child_value(0).get::<u32>().unwrap_or(0);

    // Close it ourselves: a server may ignore the timeout on critical ones.
    glib::timeout_future_seconds(5).await;
    bus.call_future(
        Some(BUS),
        PATH,
        BUS,
        "CloseNotification",
        Some(&glib::Variant::tuple_from_iter([id.to_variant()])),
        Some(glib::VariantTy::new("()").expect("a valid type")),
        gio::DBusCallFlags::NONE,
        -1,
    )
    .await?;
    Ok(())
}
