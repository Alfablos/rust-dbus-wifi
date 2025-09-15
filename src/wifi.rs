use std::fmt::{Debug, Display, Formatter};



/// A trait to define the behavior of a Wi-Fi Network
pub trait WiFiNetwork {
    #[allow(dead_code)]
    /// # Returns
    /// the network SSID
    fn ssid(&self) -> &str;
    #[allow(dead_code)]
    /// # Returns
    /// The radio device MAC address
    fn bssid(&self) -> &str;
    #[allow(dead_code)]
    /// # Returns
    /// The signal strength
    fn strength(&self) -> u8;
}


// pub trait WifiController {
//     type Device;
//     type AccessPoint: AccessPoint;
//     type Result;
//     fn find_wifi_device(&self) -> Result<Self::Device, Box<dyn std::error::Error>>;
//     fn list_available_networks(&self) -> Vec<Self::AccessPoint>;
//     fn scan(&self, duration: Option<tokio::time::Duration>) -> Self::Result;
// }



pub enum WifiError {
    NoWiFiDevices,
    MultipleWiFiDevices,
}

impl Debug for WifiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Device not found.")

    }
}

impl Display for WifiError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Device not found.")
    }
}

impl std::error::Error for WifiError {}

