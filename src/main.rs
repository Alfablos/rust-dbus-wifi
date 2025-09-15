// cargo install zbus_xmlgen
// zbus-xmlgen --system org.freedesktop.NetworkManager /org/freedesktop/NetworkManager > networkmanager_generated.rs
// zbus-xmlgen --session org.freedesktop.Notifications /org/freedesktop/Notifications > notifications_generated.rs
// NO! zbus-xmlgen /usr/share/dbus-1/interfaces/org.freedesktop.NetworkManager.Device.Wireless.xml > networkmanager_wireless_generated.rs

mod networkmanager_generated;
mod notifications_generated;
mod notifications;
mod wifi;
mod dbus;

use zbus::Connection;
use crate::networkmanager_generated::NetworkManagerProxy;
use crate::notifications::NotificationService;
use crate::notifications_generated::NotificationsProxy;
use tokio::time::{self, Duration};


const NETWORKMANAGER_ADDRESS: &str = "org.freedesktop.NetworkManager";
const NETWORKMANAGER_DEVICE_INTERFACE_ADDRESS: &str = "org.freedesktop.NetworkManager.Device";
const NETWORKMANAGER_WIRELESS_INTERFACE_ADDRESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const NETWORKMANAGER_ACCESS_POINT_INTERFACE_ADDRESS: &str = "org.freedesktop.NetworkManager.AccessPoint";
// const NETWORKMANAGER_PATH: &str = "/org/freedesktop/NetworkManager";



#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {

    let connection = Connection::system().await?;
    let session_connection = Connection::session().await?;

    let notification_service = NotificationService::new(NotificationsProxy::new(&session_connection).await?);
    let nm_proxy = NetworkManagerProxy::new(&connection).await?;

    drop(nm_proxy);

    let wifi_device_path = dbus::find_wifi_device(&connection, &notification_service).await?;

    // let mut scan_result: Vec<Vec<DBusAccessPoint>> = vec![];

    dbus::scan(&wifi_device_path, &connection).await?;
    time::sleep(Duration::from_millis(5000)).await;

    let mut networks = dbus::list_available_networks(&wifi_device_path, &connection, false).await?;

    dbus::unique_access_points(&mut networks);

    println!(
        "{}",
        serde_json::to_string(&networks)?
    );

    // let counter = 0;
    //
    // loop {
    //     if counter >= 15 { break }
    //
    //     let mut networks = wifi::list_available_networks(&wifi_device_path, &connection, false).await?;
    //
    //     // networks.sort();
    //     unique_access_points(&mut networks);
    //
    //     networks
    //         .iter()
    //         .for_each(|net| println!("{}", net));
    //     println!("{}", networks.len());
    //     println!();
    //
    //     scan_result.push(networks);
    //
    //     thread::sleep(Duration::from_millis(3000))
    // }
    //
    // // notification_service.notify("test").await;
    //
    // // networks
    // //     .iter()
    // //     .for_each(|net| println!("{}", net));
    //
    // let mut report_file = fs::OpenOptions::new()
    //     .create(true)
    //     .write(true)
    //     .open("report.json")
    //     .await?;
    //
    // report_file.write_all(
    //     &serde_json::to_vec(&scan_result)?
    // ).await.expect("Unable to write to report.json");
    //
    Ok(())
}


// fn device_state_to_str(state: u32) -> &'static str {
//     match state {
//         10 => "Disconnected",
//         20 => "Disconnecting",
//         30 => "Connecting",
//         40 => "Connected",
//         _ => "Unknown",
//     }
// }


// fn device_type_to_string(device_type: u32) -> String {
//     match device_type {
//         0 => "NM_DEVICE_TYPE_UNKNOWN",
//         1 => "NM_DEVICE_TYPE_ETHERNET",
//         2 => "NM_DEVICE_TYPE_WIFI",
//         3 => "NM_DEVICE_TYPE_UNUSED1",
//         4 => "NM_DEVICE_TYPE_UNUSED2",
//         5 => "NM_DEVICE_TYPE_BT",
//         6 => "NM_DEVICE_TYPE_OLPC_MESH",
//         7 => "NM_DEVICE_TYPE_WIMAX",
//         8 => "NM_DEVICE_TYPE_MODEM",
//         9 => "NM_DEVICE_TYPE_INFINIBAND",
//         10 => "NM_DEVICE_TYPE_BOND",
//         11 => "NM_DEVICE_TYPE_VLAN",
//         12 => "NM_DEVICE_TYPE_ADSL",
//         13 => "NM_DEVICE_TYPE_BRIDGE",
//         14 => "NM_DEVICE_TYPE_GENERIC",
//         15 => "NM_DEVICE_TYPE_TEAM",
//         16 => "NM_DEVICE_TYPE_TUN",
//         17 => "NM_DEVICE_TYPE_IP_TUNNEL",
//         18 => "NM_DEVICE_TYPE_MACVLAN",
//         19 => "NM_DEVICE_TYPE_VXLAN",
//         20 => "NM_DEVICE_TYPE_VETH",
//         21 => "NM_DEVICE_TYPE_MACSEC",
//         22 => "NM_DEVICE_TYPE_DUMMY",
//         23 => "NM_DEVICE_TYPE_PPP",
//         24 => "NM_DEVICE_TYPE_OVS_INTERFACE",
//         25 => "NM_DEVICE_TYPE_OVS_PORT",
//         26 => "NM_DEVICE_TYPE_OVS_BRIDGE",
//         27 => "NM_DEVICE_TYPE_WPAN",
//         28 => "NM_DEVICE_TYPE_6LOWPAN",
//         29 => "NM_DEVICE_TYPE_WIREGUARD",
//         30 => "NM_DEVICE_TYPE_WIFI_P2P",
//         _ => "unknown, non dbus"
//     }.into()
// }
//
// fn interface_connectivity_state_to_string(connectivity_state: u32) -> String {
//     match connectivity_state {
//         0 => "NM_CONNECTIVITY_UNKNOWN",
//         1 => "NM_CONNECTIVITY_NONE",
//         2 => "NM_CONNECTIVITY_PORTAL",
//         3 => "NM_CONNECTIVITY_LIMITED",
//         4 => "NM_CONNECTIVITY_FULL",
//         _ => "unknown, non dbus"
//     }.into()
// }
//
// fn network_manager_connectivity_state(connectivity_state: u32) -> String {
//     match connectivity_state {
//         0 => "NM_STATE_UNKNOWN",
//         10 => "NM_STATE_ASLEEP",
//         20 => "NM_STATE_DISCONNECTED",
//         30 => "NM_STATE_DISCONNECTING",
//         40 => "NM_STATE_CONNECTING",
//         50 => "NM_STATE_CONNECTED_LOCAL",
//         60 => "NM_STATE_CONNECTED_SITE",
//         70 => "NM_STATE_CONNECTED_GLOBAL",
//         _ => "unknown, non dbus"
//     }.into()
// }
