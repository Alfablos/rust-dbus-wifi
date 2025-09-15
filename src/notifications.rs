#![allow(dead_code)]
#![allow(unused_variables)]

use std::collections::HashMap;
use std::time::Duration;
use crate::notifications_generated::NotificationsProxy;


struct Action {
    key: String,
    label: String
}

struct Notification<'a> {
    app_name: &'a str,
    // Setting ReplacesID atomically replaces the notification with this ID.
    // Optional.
    replaces_id: u32,
    // See predefined icons here: http://standards.freedesktop.org/icon-naming-spec/icon-naming-spec-latest.html
    // Optional.
    app_icon: &'a str,
    summary: &'a str,
    body: &'a str,
    // Actions are tuples of (action_key, label), e.g.: []Action{"cancel", "Cancel", "open", "Open"}
    actions: &'a[&'a str],
    hints: HashMap<&'a str, &'a zbus::zvariant::Value<'a>>,
    // ExpireTimeout: duration to show notification. See also ExpireTimeoutSetByNotificationServer and ExpireTimeoutNever.
    expire_timeout: Duration
}


pub struct NotificationService<'c> {
    proxy: NotificationsProxy<'c>
}

impl<'c> NotificationService<'c> {
    pub fn new(proxy: NotificationsProxy<'c>) -> Self  {
        Self { proxy }
    }
    // pub fn notify_err(&self, placeholder: &str) {}
    pub async fn notify(&self, message: &str) -> zbus::Result<()> {
        let x = self.proxy.notify(
            "my-app",
            0,
            "", // Icon location
            "A summary", "Some body",
            &[],
            HashMap::new(),
            5000,
        ).await?;

        println!("{x}");
        
        Ok(())
    }
}