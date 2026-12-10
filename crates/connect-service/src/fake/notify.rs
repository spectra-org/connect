//! The fake's notifications plugin (plugins/notifications/notificationsplugin.h,
//! notification.h): the list, and one object per notification.

use zbus::interface;

use super::Shared;

pub struct Notifications(pub Shared, pub String);

#[interface(name = "org.kde.kdeconnect.device.notifications")]
impl Notifications {
    #[zbus(name = "activeNotifications")]
    fn active_notifications(&self) -> Vec<String> {
        let w = self.0.lock().unwrap();
        w.devices[&self.1]
            .notifications
            .iter()
            .map(|n| n[0].clone())
            .collect()
    }
}

/// Device id, notification id.
pub struct Notification(pub Shared, pub String, pub String);

impl Notification {
    fn field(&self, i: usize) -> String {
        let w = self.0.lock().unwrap();
        w.devices[&self.1]
            .notifications
            .iter()
            .find(|n| n[0] == self.2)
            .map(|n| n[i].clone())
            .unwrap_or_default()
    }
}

#[interface(name = "org.kde.kdeconnect.device.notifications.notification")]
impl Notification {
    #[zbus(property, name = "internalId")]
    fn internal_id(&self) -> String {
        self.2.clone()
    }

    #[zbus(property, name = "appName")]
    fn app_name(&self) -> String {
        self.field(1)
    }

    #[zbus(property, name = "title")]
    fn title(&self) -> String {
        self.field(2)
    }

    #[zbus(property, name = "text")]
    fn text(&self) -> String {
        self.field(3)
    }

    #[zbus(property, name = "dismissable")]
    fn dismissable(&self) -> bool {
        true
    }

    #[zbus(property, name = "replyId")]
    fn reply_id(&self) -> String {
        String::new()
    }
}
