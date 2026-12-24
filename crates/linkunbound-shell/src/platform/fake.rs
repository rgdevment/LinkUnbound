//! The double: answers what the test tells it and remembers what it was asked.

use super::{
    Appearance, Arrival, Browsers, Channel, Claim, Clipboard, Dressing, Event, Focus, Fonts, Icons,
    Keyboard, LinkSource, NoTray, OpenWith, Placing, Shape, Shortcut, Tray, WindowEvents,
};
use crate::opener::Offered;
use interprocess::local_socket::{ListenerOptions, Name, Stream};
use linkunbound_core::fonts::Family;
use linkunbound_core::{Browser, Origin};
use slint::winit_030::winit::event::WindowEvent;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub use linkunbound_platform::fake::{MacLike, OtherLike, WindowsLike};

pub trait Profile {
    const SETTINGS_SCALE: u32;
    const IN_POINTS: bool;
    const HALO: f32;
    const SWALLOWS_THE_DRAG_RELEASE: bool;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool;
    const TAKES_THE_FRONT_BACK: bool;
    const YIELDS_AFTER_A_NOTICE: bool;
    const HEARS_ITS_OWN_FOCUS: bool;
    const ROUNDS_ITS_OWN_CORNER: bool;
    const COMMAND_IS_META: bool;
    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool;
    const TEMPLATE: bool;
    const IN_FRONT_UNTIL_TOLD: bool;
    const TINT: f32;
    const SHAPE: Shape;
    const TOLD_BY_THE_SENDER: bool;
    const COPIES_THROUGH_THE_WINDOW: bool;
}

impl Profile for WindowsLike {
    const SETTINGS_SCALE: u32 = 1;
    const IN_POINTS: bool = false;
    const HALO: f32 = 18.0;
    const SWALLOWS_THE_DRAG_RELEASE: bool = false;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = true;
    const TAKES_THE_FRONT_BACK: bool = true;
    const YIELDS_AFTER_A_NOTICE: bool = false;
    const HEARS_ITS_OWN_FOCUS: bool = false;
    const ROUNDS_ITS_OWN_CORNER: bool = false;
    const COMMAND_IS_META: bool = false;
    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = false;
    const TEMPLATE: bool = false;
    const IN_FRONT_UNTIL_TOLD: bool = false;
    const TINT: f32 = 0.8;
    const SHAPE: Shape = Shape::WINDOWS;
    const TOLD_BY_THE_SENDER: bool = false;
    const COPIES_THROUGH_THE_WINDOW: bool = false;
}

impl Profile for MacLike {
    const SETTINGS_SCALE: u32 = 2;
    const IN_POINTS: bool = true;
    const HALO: f32 = 0.0;
    const SWALLOWS_THE_DRAG_RELEASE: bool = true;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = false;
    const TAKES_THE_FRONT_BACK: bool = false;
    const YIELDS_AFTER_A_NOTICE: bool = true;
    const HEARS_ITS_OWN_FOCUS: bool = false;
    const ROUNDS_ITS_OWN_CORNER: bool = true;
    const COMMAND_IS_META: bool = true;
    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = true;
    const TEMPLATE: bool = true;
    const IN_FRONT_UNTIL_TOLD: bool = false;
    const TINT: f32 = 0.6;
    const SHAPE: Shape = Shape::MACOS;
    const TOLD_BY_THE_SENDER: bool = false;
    const COPIES_THROUGH_THE_WINDOW: bool = false;
}

impl Profile for OtherLike {
    const SETTINGS_SCALE: u32 = 1;
    const IN_POINTS: bool = false;
    const HALO: f32 = 18.0;
    const SWALLOWS_THE_DRAG_RELEASE: bool = false;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = false;
    const TAKES_THE_FRONT_BACK: bool = false;
    const YIELDS_AFTER_A_NOTICE: bool = false;
    const HEARS_ITS_OWN_FOCUS: bool = false;
    const ROUNDS_ITS_OWN_CORNER: bool = false;
    const COMMAND_IS_META: bool = false;
    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = false;
    const TEMPLATE: bool = false;
    const IN_FRONT_UNTIL_TOLD: bool = true;
    const TINT: f32 = 0.77;
    const SHAPE: Shape = Shape::GNOME;
    const TOLD_BY_THE_SENDER: bool = false;
    const COPIES_THROUGH_THE_WINDOW: bool = false;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Worn {
    Glass { dark: bool, corner: f64 },
    NoGlass,
    Solid { dark: bool },
    SeeThrough,
    OffTheTaskbar { corner: f64 },
    NeverActivates,
}

#[derive(Debug)]
pub struct System<P = OtherLike> {
    browsers: Vec<Browser>,
    icons: Vec<String>,
    asked_icons: RefCell<Vec<(String, String, u32)>>,
    clicked_in: Option<Origin>,
    sent_from: Option<Origin>,
    came_with: Option<String>,
    kept_tokens: RefCell<Vec<String>>,
    next_token: Option<String>,
    programs: Vec<(String, String)>,
    watched: Cell<usize>,
    cursor: Option<(i32, i32)>,
    work_area: Option<(i32, i32, i32, i32)>,
    front: Cell<Option<isize>>,
    front_is_ours: Cell<Option<bool>>,
    yielded: Cell<usize>,
    light: bool,
    blends: bool,
    see_through: bool,
    tint: Option<f32>,
    accent: Option<[f32; 3]>,
    shape: Option<Shape>,
    contrast: bool,
    native_glass: bool,
    system_rounds: bool,
    bear_windows: bool,
    worn: RefCell<Vec<(isize, Worn)>>,
    stacked: RefCell<Vec<(isize, isize, isize)>>,
    shift: bool,
    digits: Vec<(char, u32)>,
    copies: bool,
    copied: RefCell<Vec<String>>,
    events_heard: Cell<usize>,
    claim_answers: RefCell<VecDeque<Claim>>,
    claims: RefCell<Vec<(Option<String>, bool)>>,
    settling: RefCell<VecDeque<Claim>>,
    presses: Cell<usize>,
    put_down: Cell<usize>,
    system_font: Option<String>,
    families: Vec<Family>,
    offered: Vec<(String, Offered)>,
    package: Option<String>,
    opened_with: RefCell<Vec<(String, String, PathBuf)>>,
    address: String,
    has_room: bool,
    resident: bool,
    sockets_opened: RefCell<Vec<String>>,
    handed_over: RefCell<Vec<(String, String)>>,
    arriving: Vec<Event>,
    listens: bool,
    bundled: bool,
    comes_back: Cell<usize>,
    drawing: &'static [u8],
    profile: PhantomData<P>,
}

impl<P> Default for System<P> {
    fn default() -> Self {
        Self {
            browsers: Vec::new(),
            icons: Vec::new(),
            asked_icons: RefCell::new(Vec::new()),
            clicked_in: None,
            sent_from: None,
            came_with: None,
            kept_tokens: RefCell::new(Vec::new()),
            next_token: None,
            programs: Vec::new(),
            watched: Cell::new(0),
            cursor: None,
            work_area: None,
            front: Cell::new(None),
            front_is_ours: Cell::new(None),
            yielded: Cell::new(0),
            light: false,
            blends: false,
            see_through: false,
            tint: None,
            accent: None,
            shape: None,
            contrast: false,
            native_glass: false,
            system_rounds: false,
            bear_windows: true,
            worn: RefCell::new(Vec::new()),
            stacked: RefCell::new(Vec::new()),
            shift: false,
            digits: Vec::new(),
            copies: false,
            copied: RefCell::new(Vec::new()),
            events_heard: Cell::new(0),
            claim_answers: RefCell::new(VecDeque::new()),
            claims: RefCell::new(Vec::new()),
            settling: RefCell::new(VecDeque::new()),
            presses: Cell::new(0),
            put_down: Cell::new(0),
            system_font: None,
            families: Vec::new(),
            offered: Vec::new(),
            package: None,
            opened_with: RefCell::new(Vec::new()),
            address: String::new(),
            has_room: false,
            resident: false,
            sockets_opened: RefCell::new(Vec::new()),
            handed_over: RefCell::new(Vec::new()),
            arriving: Vec::new(),
            listens: false,
            bundled: false,
            comes_back: Cell::new(0),
            drawing: &[],
            profile: PhantomData,
        }
    }
}

impl<P> System<P> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_browser(mut self, browser: Browser) -> Self {
        self.browsers.push(browser);
        self
    }

    #[must_use]
    pub fn with_icon_for(mut self, id: impl Into<String>) -> Self {
        self.icons.push(id.into());
        self
    }

    #[must_use]
    pub fn clicked_in_from(mut self, origin: Origin) -> Self {
        self.clicked_in = Some(origin);
        self
    }

    /// What the short process finds and sends: the app it was clicked in and its token.
    #[must_use]
    pub fn sent_by(mut self, origin: Option<Origin>, token: Option<&str>) -> Self {
        self.sent_from = origin;
        self.came_with = token.map(str::to_owned);
        self
    }

    #[must_use]
    pub fn handing_on(mut self, token: impl Into<String>) -> Self {
        self.next_token = Some(token.into());
        self
    }

    #[must_use]
    pub fn kept_tokens(&self) -> Vec<String> {
        self.kept_tokens.borrow().clone()
    }

    #[must_use]
    pub fn with_program(mut self, key: impl Into<String>, program: impl Into<String>) -> Self {
        self.programs.push((key.into(), program.into()));
        self
    }

    #[must_use]
    pub fn with_cursor(mut self, x: i32, y: i32) -> Self {
        self.cursor = Some((x, y));
        self
    }

    #[must_use]
    pub fn with_work_area(mut self, x: i32, y: i32, width: i32, height: i32) -> Self {
        self.work_area = Some((x, y, width, height));
        self
    }

    #[must_use]
    pub fn with_front(self, window: isize, ours: bool) -> Self {
        self.front.set(Some(window));
        self.front_is_ours.set(Some(ours));
        self
    }

    #[must_use]
    pub fn with_look(mut self, light: bool, blends: bool, see_through: bool, tint: f32) -> Self {
        self.light = light;
        self.blends = blends;
        self.see_through = see_through;
        self.tint = Some(tint);
        self
    }

    /// The corners of another desktop than the profile's own, as KDE's on a Unix.
    #[must_use]
    pub fn with_shape(mut self, shape: Shape) -> Self {
        self.shape = Some(shape);
        self
    }

    /// A session where no window can be put beside another, as under Wayland.
    #[must_use]
    pub fn without_bear_windows(mut self) -> Self {
        self.bear_windows = false;
        self
    }

    #[must_use]
    pub fn asking_for_contrast(mut self, contrast: bool) -> Self {
        self.contrast = contrast;
        self
    }

    #[must_use]
    pub fn with_accent(mut self, accent: Option<[f32; 3]>) -> Self {
        self.accent = accent;
        self
    }

    #[must_use]
    pub fn with_glass(mut self, native: bool, system_rounds: bool) -> Self {
        self.native_glass = native;
        self.system_rounds = system_rounds;
        self
    }

    #[must_use]
    pub fn with_shift_down(mut self) -> Self {
        self.shift = true;
        self
    }

    #[must_use]
    pub fn with_digit_behind(mut self, typed: char, digit: u32) -> Self {
        self.digits.push((typed, digit));
        self
    }

    #[must_use]
    pub fn copying(mut self) -> Self {
        self.copies = true;
        self
    }

    #[must_use]
    pub fn with_system_font(mut self, name: impl Into<String>) -> Self {
        self.system_font = Some(name.into());
        self
    }

    #[must_use]
    pub fn with_family(mut self, family: Family) -> Self {
        self.families.push(family);
        self
    }

    #[must_use]
    pub fn offering(mut self, kind: impl Into<String>, app: Offered) -> Self {
        self.offered.push((kind.into(), app));
        self
    }

    #[must_use]
    pub fn packaged_as(mut self, key: impl Into<String>) -> Self {
        self.package = Some(key.into());
        self
    }

    #[must_use]
    pub fn at_address(mut self, address: impl Into<String>, has_room: bool) -> Self {
        self.address = address.into();
        self.has_room = has_room;
        self
    }

    #[must_use]
    pub fn with_a_resident(mut self) -> Self {
        self.resident = true;
        self
    }

    #[must_use]
    pub fn listening_to(mut self, events: Vec<Event>) -> Self {
        self.listens = true;
        self.arriving = events;
        self
    }

    #[must_use]
    pub fn bundled(mut self) -> Self {
        self.bundled = true;
        self
    }

    #[must_use]
    pub fn drawn_as(mut self, drawing: &'static [u8]) -> Self {
        self.drawing = drawing;
        self
    }

    #[must_use]
    pub fn asked_icons(&self) -> Vec<(String, String, u32)> {
        self.asked_icons.borrow().clone()
    }

    #[must_use]
    pub fn watched(&self) -> usize {
        self.watched.get()
    }

    #[must_use]
    pub fn yielded(&self) -> usize {
        self.yielded.get()
    }

    /// The person clicks another window while the test runs.
    pub fn brings_forward(&self, window: isize, ours: bool) {
        self.front.set(Some(window));
        self.front_is_ours.set(Some(ours));
    }

    #[must_use]
    pub fn worn(&self) -> Vec<(isize, Worn)> {
        self.worn.borrow().clone()
    }

    #[must_use]
    pub fn stacked(&self) -> Vec<(isize, isize, isize)> {
        self.stacked.borrow().clone()
    }

    #[must_use]
    pub fn events_heard(&self) -> usize {
        self.events_heard.get()
    }

    /// Each claim takes the next answer; with none left, a shortcut asked for is simply held.
    #[must_use]
    pub fn answering_claims(self, answers: impl IntoIterator<Item = Claim>) -> Self {
        self.claim_answers.borrow_mut().extend(answers);
        self
    }

    pub fn settles_later(&self, claim: Claim) {
        self.settling.borrow_mut().push_back(claim);
    }

    pub fn press(&self) {
        self.presses.set(self.presses.get() + 1);
    }

    #[must_use]
    pub fn claims(&self) -> Vec<(Option<String>, bool)> {
        self.claims.borrow().clone()
    }

    pub fn times_put_down(&self) -> usize {
        self.put_down.get()
    }

    #[must_use]
    pub fn copied(&self) -> Vec<String> {
        self.copied.borrow().clone()
    }

    #[must_use]
    pub fn opened_with(&self) -> Vec<(String, String, PathBuf)> {
        self.opened_with.borrow().clone()
    }

    #[must_use]
    pub fn sockets_opened(&self) -> Vec<String> {
        self.sockets_opened.borrow().clone()
    }

    #[must_use]
    pub fn handed_over(&self) -> Vec<(String, String)> {
        self.handed_over.borrow().clone()
    }

    #[must_use]
    pub fn came_back(&self) -> usize {
        self.comes_back.get()
    }

    fn wore(&self, window: isize, worn: Worn) {
        self.worn.borrow_mut().push((window, worn));
    }
}

impl<P> Browsers for System<P> {
    fn installed(&self) -> Vec<Browser> {
        self.browsers.clone()
    }
}

impl<P: Profile> Icons for System<P> {
    const SETTINGS_SCALE: u32 = P::SETTINGS_SCALE;

    fn icon(&self, source: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf> {
        self.asked_icons
            .borrow_mut()
            .push((source.to_owned(), id.to_owned(), side));
        self.icons
            .iter()
            .any(|one| one == id)
            .then(|| dir.join(format!("{id}.png")))
    }
}

impl<P: Profile> LinkSource for System<P> {
    type Watching = ();

    const TOLD_BY_THE_SENDER: bool = P::TOLD_BY_THE_SENDER;

    fn watch(&self) {
        self.watched.set(self.watched.get() + 1);
    }

    fn clicked_in(&self) -> Option<Origin> {
        self.clicked_in.clone()
    }

    fn sent_from(&self) -> Option<Origin> {
        self.sent_from.clone()
    }

    fn program_of(&self, origin: &Origin) -> Option<String> {
        self.programs
            .iter()
            .find(|(key, _)| *key == origin.key)
            .map(|(_, program)| program.clone())
    }
}

impl<P: Profile> Placing for System<P> {
    const IN_POINTS: bool = P::IN_POINTS;
    const HALO: f32 = P::HALO;
    const SWALLOWS_THE_DRAG_RELEASE: bool = P::SWALLOWS_THE_DRAG_RELEASE;
    const PLACES_AGAIN_AT_A_NEW_SCALE: bool = P::PLACES_AGAIN_AT_A_NEW_SCALE;

    fn cursor(&self) -> Option<(i32, i32)> {
        self.cursor
    }

    fn work_area_at(&self, _x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
        self.work_area
    }
}

impl<P: Profile> Focus for System<P> {
    const TAKES_THE_FRONT_BACK: bool = P::TAKES_THE_FRONT_BACK;
    const YIELDS_AFTER_A_NOTICE: bool = P::YIELDS_AFTER_A_NOTICE;
    const HEARS_ITS_OWN_FOCUS: bool = P::HEARS_ITS_OWN_FOCUS;

    fn take_the_keyboard(&self, window: isize) {
        self.front.set(Some(window));
        self.front_is_ours.set(Some(true));
    }

    fn is_in_front(&self, window: isize) -> bool {
        self.front
            .get()
            .map_or(P::IN_FRONT_UNTIL_TOLD, |front| front == window)
    }

    fn front_is_ours(&self) -> bool {
        self.front_is_ours.get().unwrap_or(P::IN_FRONT_UNTIL_TOLD)
    }

    fn front_window(&self) -> isize {
        self.front.get().unwrap_or(0)
    }

    fn let_whoever_opens_next_come_forward(&self) {
        self.yielded.set(self.yielded.get() + 1);
    }

    fn token_we_came_with(&self) -> Option<String> {
        self.came_with.clone()
    }

    fn keep_for_the_next_window(&self, token: String) {
        self.kept_tokens.borrow_mut().push(token);
    }

    fn token_for_whoever_opens_next(&self) -> Option<String> {
        self.next_token.clone()
    }
}

impl<P: Profile> Appearance for System<P> {
    fn light_windows(&self) -> bool {
        self.light
    }

    fn blends(&self) -> bool {
        self.blends
    }

    fn see_through(&self) -> bool {
        self.see_through
    }

    fn tint(&self) -> f32 {
        self.tint.unwrap_or(P::TINT)
    }

    fn accent(&self) -> Option<[f32; 3]> {
        self.accent
    }

    fn shape(&self) -> Shape {
        self.shape.unwrap_or(P::SHAPE)
    }

    fn asks_for_contrast(&self) -> bool {
        self.contrast
    }
}

impl<P: Profile> Dressing for System<P> {
    const ROUNDS_ITS_OWN_CORNER: bool = P::ROUNDS_ITS_OWN_CORNER;

    fn native_glass(&self) -> bool {
        self.native_glass
    }

    fn wear_glass(&self, window: isize, dark: bool, corner: f64) -> bool {
        if self.native_glass {
            self.wore(window, Worn::Glass { dark, corner });
        }
        self.native_glass
    }

    fn take_off_glass(&self, window: isize) {
        self.wore(window, Worn::NoGlass);
    }

    fn wear_solid(&self, window: isize, dark: bool) {
        self.wore(window, Worn::Solid { dark });
    }

    fn system_rounds(&self) -> bool {
        self.system_rounds
    }

    fn keep_see_through(&self, window: isize) {
        self.wore(window, Worn::SeeThrough);
    }

    fn keep_off_the_taskbar(&self, window: isize, corner: f64) {
        self.wore(window, Worn::OffTheTaskbar { corner });
    }

    fn never_activates(&self, window: isize) {
        self.wore(window, Worn::NeverActivates);
    }

    fn stack(&self, head: isize, paws: isize, picker: isize) {
        self.stacked.borrow_mut().push((head, paws, picker));
    }

    fn shows_the_bear(&self) -> bool {
        self.bear_windows
    }
}

impl<P: Profile> Keyboard for System<P> {
    const COMMAND_IS_META: bool = P::COMMAND_IS_META;

    fn shift_is_down(&self) -> bool {
        self.shift
    }

    fn digit_behind(&self, typed: char) -> Option<u32> {
        self.digits
            .iter()
            .find(|(one, _)| *one == typed)
            .map(|(_, digit)| *digit)
            .or_else(|| typed.to_digit(10).filter(|d| (1..=9).contains(d)))
    }
}

impl<P: Profile> Clipboard for System<P> {
    const COPIES_THROUGH_THE_WINDOW: bool = P::COPIES_THROUGH_THE_WINDOW;

    fn copy_text(&self, text: &str) -> bool {
        if self.copies {
            self.copied.borrow_mut().push(text.to_owned());
        }
        self.copies
    }
}

impl<P> WindowEvents for System<P> {
    fn heard(&self, _window: &slint::Window, _event: &WindowEvent) {
        self.events_heard.set(self.events_heard.get() + 1);
    }
}

impl<P> Shortcut for System<P> {
    fn claim(&self, wanted: Option<&str>, asked: bool) -> Claim {
        self.claims
            .borrow_mut()
            .push((wanted.map(str::to_owned), asked));
        let Some(wanted) = wanted else {
            return Claim::Off;
        };
        self.claim_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| Claim::Held(wanted.to_owned()))
    }

    fn settled(&self) -> Option<Claim> {
        self.settling.borrow_mut().pop_front()
    }

    fn pressed(&self) -> bool {
        self.presses.replace(0) > 0
    }

    fn put_down(&self) {
        self.put_down.set(self.put_down.get() + 1);
    }
}

impl<P> Fonts for System<P> {
    fn system(&self) -> Option<String> {
        self.system_font.clone()
    }

    fn installed(&self, name: &str) -> bool {
        self.families.iter().any(|family| family.name == name)
    }

    fn families(&self) -> Vec<Family> {
        self.families.clone()
    }
}

impl<P> OpenWith for System<P> {
    fn offered(&self, kind: &str) -> Vec<Offered> {
        self.offered
            .iter()
            .filter(|(listed, _)| listed == kind)
            .map(|(_, app)| app.clone())
            .collect()
    }

    fn open(&self, key: &str, kind: &str, path: &Path) -> bool {
        self.opened_with
            .borrow_mut()
            .push((key.to_owned(), kind.to_owned(), path.to_path_buf()));
        self.offered
            .iter()
            .any(|(listed, app)| listed == kind && app.key == key)
    }

    fn key_of(&self, exe: &str) -> String {
        exe.to_owned()
    }

    fn is_this_package(&self, key: &str) -> bool {
        self.package.as_deref() == Some(key)
    }

    fn app_icon(&self, _source: &str, _id: &str, _dir: &Path, _side: u32) -> Option<String> {
        None
    }
}

impl<P> Channel for System<P> {
    type Room = ();

    fn address(&self) -> String {
        self.address.clone()
    }

    fn named<'a>(&self, _socket: &'a str) -> Option<Name<'a>> {
        None
    }

    fn room(&self, _socket: &str) -> Option<()> {
        self.has_room.then_some(())
    }

    fn only_this_user<'a>(&self, options: ListenerOptions<'a>) -> Option<ListenerOptions<'a>> {
        self.has_room.then_some(options)
    }

    fn read_by(_stream: &Stream, _into: &mut [u8], _until: Instant) -> std::io::Result<usize> {
        Ok(0)
    }

    fn opened(&self, socket: &str) {
        self.sockets_opened.borrow_mut().push(socket.to_owned());
    }

    fn hand_over_at(&self, socket: &str, line: &str) -> bool {
        self.handed_over
            .borrow_mut()
            .push((socket.to_owned(), line.to_owned()));
        self.resident
    }
}

impl<P: Profile> Arrival for System<P> {
    type Listening = ();

    const DECIDES_LATER_ON_A_PLAIN_LAUNCH: bool = P::DECIDES_LATER_ON_A_PLAIN_LAUNCH;

    fn listen(&self, on: impl Fn(Event) + 'static) -> Option<()> {
        if !self.listens {
            return None;
        }
        self.arriving.iter().cloned().for_each(on);
        Some(())
    }

    fn is_bundled(&self) -> bool {
        self.bundled
    }

    fn leave_for_settings(&self) -> Option<String> {
        None
    }

    fn before_the_first_window(&self) -> Result<(), slint::PlatformError> {
        Ok(())
    }

    fn comes_back_after_updates(&self) {
        self.comes_back.set(self.comes_back.get() + 1);
    }
}

impl<P: Profile> Tray for System<P> {
    const TEMPLATE: bool = P::TEMPLATE;

    type Host = NoTray;

    fn drawing(&self) -> &'static [u8] {
        self.drawing
    }

    fn host(&self, _words: &linkunbound_core::Strings) -> Option<NoTray> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{MacLike, OtherLike, Profile, System, WindowsLike, Worn};
    use crate::opener::Offered;
    use crate::platform::{
        Appearance, Arrival, Browsers, Channel, Clipboard, Dressing, Event, Focus, Fonts, Icons,
        Keyboard, LinkSource, OpenWith, Placing, Shape, Tray,
    };
    use linkunbound_core::fonts::Family;
    use linkunbound_core::{Browser, Origin};
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;

    fn origin(key: &str) -> Origin {
        Origin {
            key: key.to_owned(),
            label: key.to_owned(),
        }
    }

    #[test]
    fn no_fake_system_makes_the_browser_wait_for_the_notice() {
        assert!(!System::<WindowsLike>::default().the_browser_waits_for_the_notice());
        assert!(!System::<MacLike>::default().the_browser_waits_for_the_notice());
        assert!(!System::<OtherLike>::default().the_browser_waits_for_the_notice());
        i_slint_backend_testing::init_no_event_loop();
        let picker = crate::Picker::new().expect("a window");
        System::<OtherLike>::default()
            .notice_lends_its_focus(slint::ComponentHandle::window(&picker));
    }

    #[test]
    fn each_profile_keeps_the_constants_its_system_has_today() {
        const {
            assert!(<System<MacLike> as Placing>::IN_POINTS);
            assert!(!<System<WindowsLike> as Placing>::IN_POINTS);
            assert!(<System<MacLike> as Placing>::SWALLOWS_THE_DRAG_RELEASE);
            assert!(!<System<WindowsLike> as Placing>::SWALLOWS_THE_DRAG_RELEASE);
            assert!(!<System<OtherLike> as Placing>::SWALLOWS_THE_DRAG_RELEASE);
            assert!(<System<WindowsLike> as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE);
            assert!(!<System<MacLike> as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE);
            assert!(!<System<OtherLike> as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE);
            assert!(<System<WindowsLike> as Focus>::TAKES_THE_FRONT_BACK);
            assert!(!<System<OtherLike> as Focus>::TAKES_THE_FRONT_BACK);
            assert!(<System<MacLike> as Focus>::YIELDS_AFTER_A_NOTICE);
            assert!(!<System<OtherLike> as Focus>::YIELDS_AFTER_A_NOTICE);
            assert!(!<System<WindowsLike> as Focus>::HEARS_ITS_OWN_FOCUS);
            assert!(!<System<MacLike> as Focus>::HEARS_ITS_OWN_FOCUS);
            assert!(!<System<OtherLike> as Focus>::HEARS_ITS_OWN_FOCUS);
            assert!(<System<MacLike> as Dressing>::ROUNDS_ITS_OWN_CORNER);
            assert!(<System<MacLike> as Keyboard>::COMMAND_IS_META);
            assert!(!<System<OtherLike> as Keyboard>::COMMAND_IS_META);
            assert!(<System<MacLike> as Arrival>::DECIDES_LATER_ON_A_PLAIN_LAUNCH);
            assert!(<System<MacLike> as Tray>::TEMPLATE);
            assert!(!<System<OtherLike> as Tray>::TEMPLATE);
        };
        assert_eq!(<System<MacLike> as Icons>::SETTINGS_SCALE, 2);
        assert_eq!(<System<WindowsLike> as Icons>::SETTINGS_SCALE, 1);
        assert!((<System<OtherLike> as Placing>::HALO - 18.0).abs() < f32::EPSILON);
        assert!((<System<WindowsLike> as Placing>::HALO - 18.0).abs() < f32::EPSILON);
        assert!(<System<MacLike> as Placing>::HALO.abs() < f32::EPSILON);
    }

    #[test]
    fn the_double_tells_the_token_and_the_app_it_was_given() {
        use crate::platform::conformance;
        let quiet = System::<OtherLike>::new();
        assert_eq!(quiet.token_we_came_with(), None);
        assert_eq!(quiet.sent_from(), None);
        assert_eq!(quiet.token_for_whoever_opens_next(), None);
        assert!(quiet.kept_tokens().is_empty());

        let told = System::<OtherLike>::new()
            .sent_by(Some(origin("org.kde.konsole")), Some("kwin-4"))
            .handing_on("kwin-5");
        assert_eq!(told.token_we_came_with().as_deref(), Some("kwin-4"));
        assert_eq!(told.sent_from(), Some(origin("org.kde.konsole")));
        assert_eq!(
            told.token_for_whoever_opens_next().as_deref(),
            Some("kwin-5")
        );
        told.keep_for_the_next_window("kwin-6".to_owned());
        told.keep_for_the_next_window("kwin-7".to_owned());
        assert_eq!(told.kept_tokens(), ["kwin-6", "kwin-7"]);
        conformance::link_source(&System::<WindowsLike>::new());
    }

    /// Only a system whose compositor wants the picker kept says so; the rest put it away.
    #[test]
    fn a_system_that_says_nothing_holds_no_picker_for_the_browser() {
        let quiet = System::<OtherLike>::new();
        assert!(!quiet.holds_the_picker_for_the_browser());
        quiet.picker_held(true);
        assert!(!quiet.holds_the_picker_for_the_browser());
    }

    #[test]
    fn the_double_keeps_the_contracts_of_the_keyboard_and_the_clipboard() {
        use crate::platform::conformance;
        conformance::keyboard(&System::<WindowsLike>::new());
        conformance::keyboard(&System::<MacLike>::new().with_shift_down());
        conformance::keyboard(&System::<OtherLike>::new());
        conformance::focus(&System::<WindowsLike>::new());
        conformance::focus(&System::<MacLike>::new());
        conformance::focus(&System::<OtherLike>::new());
        conformance::clipboard_refuses(&System::<OtherLike>::new());
    }

    #[test]
    fn it_answers_what_it_was_told_and_nothing_else() {
        let browser = Browser {
            id: "firefox".into(),
            name: "Firefox".into(),
            exe: "firefox".into(),
            ..Default::default()
        };
        let system = System::<OtherLike>::new()
            .with_browser(browser.clone())
            .clicked_in_from(origin("mail"))
            .with_program("mail", "/usr/bin/mail")
            .with_cursor(10, 20)
            .with_work_area(0, 0, 800, 600)
            .with_shift_down()
            .with_digit_behind('&', 1)
            .with_system_font("Inter");
        assert_eq!(Browsers::installed(&system), vec![browser]);
        assert_eq!(system.clicked_in(), Some(origin("mail")));
        assert_eq!(
            system.program_of(&origin("mail")).as_deref(),
            Some("/usr/bin/mail")
        );
        assert_eq!(system.program_of(&origin("chat")), None);
        assert_eq!(system.cursor(), Some((10, 20)));
        assert_eq!(system.work_area_at(10, 20), Some((0, 0, 800, 600)));
        assert!(system.shift_is_down());
        assert_eq!(system.digit_behind('&'), Some(1));
        assert_eq!(system.digit_behind('1'), Some(1));
        assert_eq!(system.digit_behind('9'), Some(9));
        assert_eq!(system.digit_behind('0'), None);
        assert_eq!(system.digit_behind('é'), None);
        assert_eq!(system.system().as_deref(), Some("Inter"));

        let silent = System::<OtherLike>::new();
        assert!(Browsers::installed(&silent).is_empty());
        assert_eq!(silent.clicked_in(), None);
        assert_eq!(silent.cursor(), None);
        assert!(!silent.shift_is_down());
        assert!(!silent.copy_text("https://example.com"));
        assert!(silent.copied().is_empty());
    }

    #[test]
    fn the_accent_it_was_given_comes_back_and_none_is_the_default() {
        assert_eq!(System::<OtherLike>::new().accent(), None);
        let system = System::<OtherLike>::new().with_accent(Some([0.1, 0.2, 0.3]));
        assert_eq!(system.accent(), Some([0.1, 0.2, 0.3]));
        assert_eq!(system.with_accent(None).accent(), None);
    }

    #[test]
    fn an_accent_inside_the_range_conforms() {
        use crate::platform::conformance;
        conformance::appearance(&System::<OtherLike>::new().with_accent(Some([0.0, 0.5, 1.0])));
        conformance::appearance(&System::<OtherLike>::new().with_accent(None));
    }

    #[test]
    #[should_panic(expected = "an accent of")]
    fn an_accent_channel_out_of_range_does_not_conform() {
        use crate::platform::conformance;
        conformance::appearance(&System::<OtherLike>::new().with_accent(Some([0.5, 1.5, 0.5])));
    }

    #[test]
    fn it_remembers_what_it_was_asked() {
        let system = System::<WindowsLike>::new()
            .with_icon_for("firefox")
            .with_glass(true, false)
            .copying();
        let dir = Path::new("icons");
        assert_eq!(
            system.icon("firefox.exe", "firefox", dir, 48),
            Some(dir.join("firefox.png"))
        );
        assert_eq!(system.icon("edge.exe", "edge", dir, 24), None);
        assert_eq!(
            system.asked_icons(),
            vec![
                ("firefox.exe".to_owned(), "firefox".to_owned(), 48),
                ("edge.exe".to_owned(), "edge".to_owned(), 24),
            ]
        );

        assert_eq!(system.watched(), 0);
        system.watch();
        system.watch();
        assert_eq!(system.watched(), 2);
        assert!(system.wear_glass(7, true, 14.0));
        system.wear_solid(8, false);
        system.take_off_glass(7);
        system.stack(1, 2, 3);
        assert_eq!(
            system.worn(),
            vec![
                (
                    7,
                    Worn::Glass {
                        dark: true,
                        corner: 14.0
                    }
                ),
                (8, Worn::Solid { dark: false }),
                (7, Worn::NoGlass),
            ]
        );
        assert_eq!(system.stacked(), vec![(1, 2, 3)]);
        assert!(system.copy_text("https://example.com"));
        assert_eq!(system.copied(), vec!["https://example.com".to_owned()]);
    }

    #[test]
    fn glass_it_lacks_is_not_worn() {
        let system = System::<OtherLike>::new();
        assert!(!system.native_glass());
        assert!(!system.system_rounds());
        assert!(!system.wear_glass(7, false, 8.0));
        assert!(system.worn().is_empty());
    }

    #[test]
    fn every_change_to_a_window_is_noted_in_order() {
        let system = System::<WindowsLike>::new().with_glass(true, true);
        assert!(system.native_glass());
        assert!(system.system_rounds());
        system.keep_see_through(4);
        system.keep_off_the_taskbar(4, 10.0);
        system.never_activates(4);
        assert_eq!(
            system.worn(),
            vec![
                (4, Worn::SeeThrough),
                (4, Worn::OffTheTaskbar { corner: 10.0 }),
                (4, Worn::NeverActivates),
            ]
        );
    }

    #[test]
    fn the_look_is_the_one_it_was_given() {
        let plain = System::<OtherLike>::new();
        assert!(!plain.light_windows());
        assert!(!plain.blends());
        assert!(!plain.see_through());

        let system = System::<OtherLike>::new().with_look(true, true, true, 0.55);
        assert!(system.light_windows());
        assert!(system.blends());
        assert!(system.see_through());
        assert!((system.tint() - 0.55).abs() < f32::EPSILON);
    }

    #[test]
    fn a_listener_is_only_this_user_s_where_the_room_is_ours() {
        use interprocess::local_socket::ListenerOptions;
        let ours = System::<OtherLike>::new().at_address("tabear.sock", true);
        assert!(ours.only_this_user(ListenerOptions::new()).is_some());
        let theirs = System::<OtherLike>::new().at_address("tabear.sock", false);
        assert!(theirs.only_this_user(ListenerOptions::new()).is_none());
    }

    /// The empty host's answers, as `look/host_baselines.rs` pins them where no host is asked.
    #[test]
    fn untold_it_starts_as_each_system_does_today() {
        let other = System::<OtherLike>::new();
        assert!(other.is_in_front(7));
        assert!(other.front_is_ours());
        assert_eq!(other.front_window(), 0);
        assert!((other.tint() - 0.77).abs() < f32::EPSILON);
        assert_eq!(other.shape(), Shape::GNOME);
        assert!(!other.asks_for_contrast());

        let windows = System::<WindowsLike>::new();
        assert!(!windows.is_in_front(7));
        assert!(!windows.front_is_ours());
        assert_eq!(windows.front_window(), 0);
        assert!((windows.tint() - 0.8).abs() < f32::EPSILON);
        assert_eq!(windows.shape(), Shape::WINDOWS);

        let mac = System::<MacLike>::new();
        assert!(!mac.is_in_front(7));
        assert!(!mac.front_is_ours());
        assert!((mac.tint() - 0.6).abs() < f32::EPSILON);
        assert_eq!(mac.shape(), Shape::MACOS);

        let kde = System::<OtherLike>::new()
            .with_shape(Shape::KDE)
            .asking_for_contrast(true);
        assert_eq!(kde.shape(), Shape::KDE);
        assert!(kde.asks_for_contrast());

        let told = System::<OtherLike>::new().with_front(5, false);
        assert!(!told.is_in_front(7));
        assert!(!told.front_is_ours());
        assert_eq!(told.front_window(), 5);
    }

    #[test]
    fn whoever_takes_the_keyboard_is_in_front() {
        let system = System::<WindowsLike>::new().with_front(5, false);
        assert!(system.is_in_front(5));
        assert!(!system.front_is_ours());
        system.take_the_keyboard(9);
        assert!(system.front_is_ours());
        assert!(system.is_in_front(9));
        assert!(!system.is_in_front(5));
        assert_eq!(system.front_window(), 9);
        assert_eq!(system.yielded(), 0);
        system.let_whoever_opens_next_come_forward();
        system.let_whoever_opens_next_come_forward();
        assert_eq!(system.yielded(), 2);
    }

    fn a_picker_takes_the_keyboard_keeps_it_past_a_notice_and_yields_when_left<P: Profile>() {
        let (picker, notice) = (9, 11);
        let system = System::<P>::new().with_front(5, false);
        let shown_over = system.front_window();
        assert!(!system.is_in_front(picker));

        system.take_the_keyboard(picker);
        assert!(system.is_in_front(picker));
        assert!(system.front_is_ours());

        system.brings_forward(notice, true);
        assert!(!system.is_in_front(picker));
        assert!(system.front_is_ours());
        system.take_the_keyboard(picker);
        assert!(system.is_in_front(picker));
        assert_eq!(system.yielded(), 0);

        system.brings_forward(6, false);
        assert!(!system.is_in_front(picker));
        assert!(!system.front_is_ours());
        assert_ne!(system.front_window(), shown_over);
        system.let_whoever_opens_next_come_forward();
        assert_eq!(system.yielded(), 1);
    }

    #[test]
    fn a_picker_s_focus_runs_the_same_round_on_every_system() {
        a_picker_takes_the_keyboard_keeps_it_past_a_notice_and_yields_when_left::<WindowsLike>();
        a_picker_takes_the_keyboard_keeps_it_past_a_notice_and_yields_when_left::<MacLike>();
        a_picker_takes_the_keyboard_keeps_it_past_a_notice_and_yields_when_left::<OtherLike>();
        const {
            assert!(
                !(<System<WindowsLike> as Focus>::TAKES_THE_FRONT_BACK
                    && <System<WindowsLike> as Focus>::YIELDS_AFTER_A_NOTICE)
            );
            assert!(
                !(<System<MacLike> as Focus>::TAKES_THE_FRONT_BACK
                    && <System<MacLike> as Focus>::YIELDS_AFTER_A_NOTICE)
            );
        };
    }

    #[test]
    fn a_document_opens_only_with_an_app_offered_for_its_kind() {
        let reader = Offered {
            key: "reader".into(),
            name: "Reader".into(),
            icon: String::new(),
            package: None,
        };
        let system = System::<WindowsLike>::new()
            .offering("pdf", reader.clone())
            .packaged_as("tabear");
        assert_eq!(system.offered("pdf"), vec![reader]);
        assert!(system.offered("html").is_empty());
        let page = PathBuf::from("page.pdf");
        assert!(system.open("reader", "pdf", &page));
        assert!(!system.open("reader", "html", &page));
        assert_eq!(system.opened_with().len(), 2);
        assert_eq!(system.key_of("Reader.exe"), "Reader.exe");
        assert!(system.is_this_package("tabear"));
        assert!(!system.is_this_package("reader"));
    }

    #[test]
    fn only_a_resident_takes_a_link_and_only_a_room_of_ours_opens() {
        let alone = System::<OtherLike>::new().at_address("tabear.sock", false);
        assert_eq!(alone.address(), "tabear.sock");
        assert_eq!(alone.room("tabear.sock"), None);
        assert!(!alone.hand_over_at("tabear.sock", "https://example.com"));

        let resident = System::<OtherLike>::new()
            .at_address("tabear.sock", true)
            .with_a_resident();
        assert_eq!(resident.room("tabear.sock"), Some(()));
        resident.opened("tabear.sock");
        assert!(resident.hand_over_at("tabear.sock", "https://example.com"));
        assert_eq!(resident.sockets_opened(), vec!["tabear.sock".to_owned()]);
        assert_eq!(
            resident.handed_over(),
            vec![("tabear.sock".to_owned(), "https://example.com".to_owned())]
        );
    }

    #[test]
    fn what_arrives_reaches_whoever_listens() {
        let deaf = System::<MacLike>::new();
        assert!(deaf.listen(|_| {}).is_none());
        assert!(!deaf.is_bundled());
        assert!(deaf.drawing().is_empty());
        assert_eq!(deaf.came_back(), 0);

        let events = vec![
            Event::Launched {
                as_login_item: false,
            },
            Event::Link("https://example.com".into()),
        ];
        let system = System::<MacLike>::new()
            .listening_to(events.clone())
            .bundled()
            .drawn_as(b"png");
        let heard = Rc::new(RefCell::new(Vec::new()));
        let ear = Rc::clone(&heard);
        assert!(
            system
                .listen(move |event| ear.borrow_mut().push(event))
                .is_some()
        );
        assert_eq!(*heard.borrow(), events);
        assert!(system.is_bundled());
        assert!(system.before_the_first_window().is_ok());
        system.comes_back_after_updates();
        assert_eq!(system.came_back(), 1);
        assert_eq!(system.drawing(), b"png");
    }

    #[test]
    fn a_family_is_installed_when_it_is_listed() {
        let family = Family {
            name: "Inter".into(),
            local: "Inter".into(),
            symbol: false,
        };
        let system = System::<OtherLike>::new().with_family(family.clone());
        assert!(Fonts::installed(&system, "Inter"));
        assert!(!Fonts::installed(&system, "Arial"));
        assert_eq!(system.families(), vec![family]);
    }
}
