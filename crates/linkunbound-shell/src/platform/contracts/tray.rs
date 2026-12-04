pub trait Tray {
    const TEMPLATE: bool;

    fn drawing(&self) -> &'static [u8];
}
