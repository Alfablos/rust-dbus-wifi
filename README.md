# D-Bus Wi-Fi
An old and simple example of how to use `NetworkManager` to scan for Wi-Fi networks via D-Bus.

Be it for your ricing fetishism or because you want to know how to start using Rust with DBus you can take a look at this example for the base logic.

## Structure
* `wifi`: a module to mimic an interface defining a common behavior for wifi-related devices
* `dbus`: an implementation that uses D-Bus
* `networkmanager_generated` and `notifications_generated` are generated via `xmlgen`:
```shell
cargo install zbus_xmlgen
zbus-xmlgen --system org.freedesktop.NetworkManager /org/freedesktop/NetworkManager > networkmanager_generated.rs
zbus-xmlgen --session org.freedesktop.Notifications /org/freedesktop/Notifications > notifications_generated.rs
```

## Build
```shell
cargo build
```

## Usage
Don't.

## Reference

* The `zbus` [book](https://dbus2.github.io/zbus/)
* [D-Bus introduction](https://dbus.freedesktop.org/doc/dbus-tutorial.html)
