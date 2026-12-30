macro_rules! assets {
    ($($name:ident => $path:literal,)*) => {
        $(pub const $name: &[u8] = include_bytes!(concat!("../../assets/", $path));)*
    };
}

assets! {
    LAYOUT_GRID => "icons/layout-grid.svg",
    PACKAGE => "icons/package.svg",
    STAR => "icons/star.svg",
    BELL => "icons/bell.svg",
    SETTINGS => "icons/settings.svg",
    PLAY => "icons/play.svg",
    PLUS => "icons/plus.svg",
    X => "icons/x.svg",
    FOLDER => "icons/folder.svg",
    HISTORY => "icons/history.svg",
    SEARCH => "icons/search.svg",
    TRASH_2 => "icons/trash-2.svg",
    DOWNLOAD => "icons/download.svg",
    GLOBE => "icons/globe.svg",
    BAN => "icons/ban.svg",
    CHEVRON_DOWN => "icons/chevron-down.svg",
    MINUS => "icons/minus.svg",
    SQUARE => "icons/square.svg",
    ARROW_UP_DOWN => "icons/arrow-up-down.svg",
    HEXAGON => "icons/hexagon.svg",
    COPY => "icons/copy.svg",
    REFRESH_CW => "icons/refresh-cw.svg",
    STOP => "icons/stop.svg",
    CLOCK => "icons/clock.svg",
    PIN => "icons/pin.svg",
    MORE => "icons/more.svg",
    LOG_OUT => "icons/log-out.svg",
}

assets! {
    AVATAR => "images/avatar.svg",
    FABRIC => "images/fabric.svg",
    NEOFORGE => "images/neoforge.svg",
    VANILLA => "images/vanilla.svg",
    AVATAR_ONLINE => "images/avatar-online.svg",
}
