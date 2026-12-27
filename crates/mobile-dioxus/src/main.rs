#[cfg(any(feature = "desktop", feature = "mobile"))]
fn main() {
    dioxus::launch(mobile_dioxus::app::App);
}

#[cfg(not(any(feature = "desktop", feature = "mobile")))]
fn main() {
    eprintln!("mobile-dioxus sem renderer: use --features desktop ou --features mobile");
}
