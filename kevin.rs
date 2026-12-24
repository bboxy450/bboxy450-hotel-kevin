// Hotel Kevin • https://github.com/bboxy450/bboxy450-hotel-kevin
// Keep origin and credit reuse. https://github.com/bboxy450/bboxy450-hotel-kevin/blob/main/ATTRIBUTION.md
// Lanternkit's bboxy browser ABI. All input and geometry stay inside this cartridge.
use std::f32::consts::TAU;
#[repr(C)]
#[derive(Default)]
struct Input {
    time: f64,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    down: u32,
    tap: u32,
}
#[link(wasm_import_module = "bboxy")]
extern "C" {
    fn input(p: *mut Input);
    fn key(code: i32) -> i32;
    fn camera(x: f32, y: f32, z: f32, yaw: f32, pitch: f32, d: f32, fov: f32);
    fn look(p: *const f32, n: i32);
    fn box_yaw(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32, glow: f32, yaw: f32);
}
const CORAL: u32 = 0xff455a;
const GOLD: u32 = 0xffb52c;
const MILK: u32 = 0xfff3cc;
const INK: u32 = 0x261c46;
const MINT: u32 = 0x6ef6b5;
const BLUE: u32 = 0x00dadd;
const ROSE: u32 = 0xff81a0;
fn b(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
    unsafe { box_yaw(x, y, z, w, h, d, c, 0., 0.) }
}
fn neon(x: f32, y: f32, z: f32, w: f32, h: f32, c: u32) {
    unsafe { box_yaw(x, y, z, w, h, 0.08, c, 2., 0.) }
}
const SIDES: [f32; 2] = [-1., 1.];
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Game {
    clock: f32,
    age: f32,
    side: i32,
    shade: i32,
    hearts: i32,
    shot: i32,
    turn: u32,
    held: i32,
    early: i32,
    room: i32,
}
impl Game {
    const fn new() -> Self {
        Self {
            clock: 0.,
            age: 0.,
            side: -1,
            shade: 0,
            hearts: 0,
            shot: 0,
            turn: 0,
            held: 0,
            early: 0,
            room: -1,
        }
    }
    fn tick(&mut self, dt: f32, press: i32) {
        self.clock += dt;
        if self.hearts == 4 || self.shot < 0 {
            self.age += dt;
            if press != 0 && self.age > 0.65 {
                let room = -self.room;
                *self = Self::new();
                self.room = room;
                self.side = room;
            }
            return;
        }
        if self.shot != 0 {
            self.age += dt;
            if self.age < 0.85 && press == 0 {
                return;
            }
            self.turn += 1;
            // Both gulls take a turn. Later sides vary with the timing of play.
            self.side = if self.turn == 1 {
                -self.room
            } else if (self.clock * 137.).fract() < 0.5 {
                -1
            } else {
                1
            };
            self.age = 0.;
            self.shot = 0;
            self.early = 0;
            self.shade = 0;
        }
        if press != 0 {
            self.shade = press;
        }
        // Wait for a first move. Later flashes can be intercepted until exposure.
        if self.turn == 0 && self.shade == 0 {
            return;
        }
        self.age += dt;
        if self.early == 0 && self.age >= 0.38 {
            self.early = expose(self.side, self.shade);
        }
        if self.age >= self.deadline() {
            self.shot = expose(self.side, self.shade);
            self.hearts = score(self.hearts, self.shot);
            self.age = 0.;
        }
    }
    fn deadline(&self) -> f32 {
        if self.turn == 0 {
            0.98
        } else {
            1.85 - 0.24 * self.hearts as f32
        }
    }
}
// The camera samples the current screen, even after a last-moment switch.
#[no_mangle]
pub extern "C" fn expose(side: i32, shade: i32) -> i32 {
    if side == shade {
        1
    } else {
        -1
    }
}
#[no_mangle]
pub extern "C" fn score(hearts: i32, shot: i32) -> i32 {
    if shot < 0 {
        0
    } else {
        hearts + 1
    }
}
static mut GAME: Game = Game::new();
#[no_mangle]
pub extern "C" fn state() -> *mut Game {
    &raw mut GAME
}
#[no_mangle]
pub extern "C" fn state_size() -> usize {
    std::mem::size_of::<Game>()
}
#[no_mangle]
pub extern "C" fn frame(dt: f32) {
    let mut i = Input::default();
    unsafe {
        input(&mut i);
        let g = &mut *state();
        let k = key(257) - key(256);
        let press = if i.tap != 0 {
            if i.x < i.w * 0.5 {
                -1
            } else {
                1
            }
        } else if k != g.held {
            k
        } else {
            0
        };
        g.tick(dt, press);
        g.held = k;
        let aspect = i.w / i.h.max(1.);
        let height = 17.5f32.max(20. / aspect);
        camera(0., 3.2, 0., 0., 0.42, height, 0.);
        let style = [
            720.,
            1.12,
            1.14,
            0.36,
            50.,
            0.32,
            0.18,
            11.,
            0.08,
            12.,
            0.012,
            0.,
            0xffeaff as f32,
            0xc794ef as f32,
            1.75,
            0xffe2bf as f32,
            3.1,
            -0.48,
            0.93,
            0.42,
            16.,
        ];
        look(style.as_ptr(), std::mem::size_of_val(&style) as i32);
        scene(g);
    }
}

fn heart(x: f32, y: f32, z: f32, a: f32, on: bool) {
    for (i, w) in [1., 3., 5., 5.].into_iter().enumerate() {
        let c = if on { CORAL } else { 0xa25b8e };
        b(x, y + a * i as f32, z, w * a, a, a, c);
    }
    for s in SIDES {
        b(
            x + s * a * 1.5,
            y + 4. * a,
            z,
            2. * a,
            a,
            a,
            if on { ROSE } else { 0xa25b8e },
        );
    }
}
fn shore(t: f32) {
    // Dusk, with a stepped sun and long reflections across the lagoon.
    for (i, c) in [
        0xff996e, 0xff8391, 0xe472a9, 0xa461a6, 0x764b9d, 0x523e89, 0x392f68,
    ]
    .into_iter()
    .enumerate()
    {
        b(0., -0.1, -20. - 4. * i as f32, 180., 0.18, 4., c);
    }
    b(0., -0.3, -60., 180., 0.4, 36., 0x302763);
    for i in -9..10 {
        let k = i as f32;
        neon(
            -8.4,
            0.95 + k * 0.29,
            -21.,
            (95. - k * k).sqrt() * 0.55,
            0.28,
            0xffd589,
        );
    }
    b(0., -0.46, 14., 180., 0.8, 64., 0x188ec0);
    for i in 0..9 {
        let col = [
            0x087db6, 0x078bc3, 0x0e9dc9, 0x17baca, 0x1ececd, 0x12b5bd, 0x079eb7, 0x0885a9,
            0x106493,
        ][i];
        b(0., -0.16, -15.9 + 4.2 * i as f32, 170., 0.29, 4.2, col);
    }
    for i in 0..230 {
        let k = i as f32;
        let x = (k * 17.23) % 48. - 24. + (t + k).sin() * 0.38;
        let z = (k * 3.57) % 38. - 17.;
        let c = if (x + 8.4).abs() < 2.2 && z < 0. {
            0xffbe93
        } else if i % 4 == 0 {
            0x85fff3
        } else {
            0x42d4e9
        };
        b(x, 0.07, z, 0.64 + 0.48 * (t * 1.4 + k).cos(), 0.06, 0.14, c);
    }
    for s in SIDES {
        for i in 0..12 {
            let x = s * (8. + i as f32 * 1.55);
            let h = 1. + (i as f32 * 2.3).cos() * 0.76;
            b(x, h * 0.5, -15., 2., h, 2., 0x75548b);
        }
    }
}
fn palm(x: f32, z: f32, t: f32) {
    let s = x.signum();
    for i in 0..12 {
        let f = i as f32;
        b(
            x + s * f * 0.085,
            f * 0.49 + 0.65,
            z,
            0.55,
            0.55,
            0.55,
            if i % 2 == 0 { 0x95425b } else { 0xbe6260 },
        );
    }
    let x = x + s;
    for i in 0..8 {
        let a = i as f32 * TAU / 8. + 0.25;
        for j in 0..6 {
            let f = j as f32;
            let r = f * 0.58;
            let y = 6.3 + f * (0.72 - 0.16 * f + 0.08 * (a + t).sin());
            unsafe {
                box_yaw(
                    x + r * a.cos(),
                    y,
                    z - r * a.sin(),
                    0.78,
                    0.45,
                    1.12 - 0.12 * f,
                    [0x086f66, 0x00b685, 0x5add83][i % 3],
                    0.,
                    a,
                );
            }
        }
    }
    for d in SIDES {
        b(x + d * 0.3, 5.9, z + 0.35, 0.51, 0.62, 0.52, 0x7b3544);
    }
}
fn hotel(g: &Game) {
    let t = g.clock;
    b(0., 0.26, -3., 18., 0.72, 8.6, 0xffad76);
    b(0., 0.36, -3., 16.6, 0.68, 9.4, 0xffdb92);
    for s in SIDES {
        palm(7.3 * s, -3., t + s);
    }
    let rise = 1. - (-4.5 * t).exp() * (t * 12.).cos();
    for floor in 0..3 {
        let n = floor as f32;
        let y = 0.7 + (1. + n * 2.) * rise;
        let width = 12. - n * 2.5;
        b(
            0.,
            y,
            -5.,
            width,
            2. * rise + 0.02,
            4.,
            [0xf75c75, 0xff8091, 0xff9e91][floor],
        );
        b(0., y + rise, -4.9, width + 0.62, 0.26, 4.7, MILK);
        b(
            0.,
            y + rise - 0.23,
            -4.9,
            width + 0.45,
            0.18,
            4.56,
            0xce395d,
        );
        for s in SIDES {
            for k in 0..(3 - floor) {
                let x = s * (2.4 + k as f32 * 1.35);
                b(x, y, -2.98, 1.03, 1.47 * rise, 0.2, 0x60285a);
                b(
                    x,
                    y,
                    -2.84,
                    0.79,
                    1.28 * rise,
                    0.1,
                    if (k + floor) % 2 == 0 {
                        0xffbe57
                    } else {
                        0x1a5b7b
                    },
                );
                b(x, y, -2.74, 0.09, 1.3 * rise, 0.1, MILK);
                b(x, y - 0.63 * rise, -2.7, 1.16, 0.15, 0.58, MILK);
            }
        }
    }
    let y = 0.7 + rise * 6.;
    b(0., y + 0.3, -4.8, 4., 0.6, 2., CORAL);
    for s in SIDES {
        b(s * 1.72, y + 0.74, -4.8, 0.12, 1.2, 0.12, GOLD);
    }
    // Brass bell
    for (i, w) in [2.45, 1.96, 1.82, 1.58, 1.18, 0.44].into_iter().enumerate() {
        b(
            0.,
            y + 0.42 + i as f32 * 0.27,
            -4.8,
            w,
            0.29,
            w * 0.72,
            if i == 1 { 0xe77c25 } else { GOLD },
        );
    }
    b(-0.52, y + 1.18, -4.11, 0.25, 0.44, 0.07, MILK);
    b(0., 2., -2.78, 3.24, 2.75, 0.46, INK);
    for s in SIDES {
        let dx = if g.hearts == 4 && s == g.room as f32 {
            g.age.min(1.) * 1.45
        } else {
            0.
        };
        b(s * (0.76 + dx), 2., -2.46, 1.44, 2.72, 0.14, 0x107184);
        b(
            s * 0.76,
            2.,
            -2.27,
            0.52,
            0.52,
            0.1,
            if s < 0. { GOLD } else { BLUE },
        );
        b(s * (0.22 + dx), 1.9, -2.34, 0.12, 0.6, 0.14, GOLD);
    }
    for i in -5..6 {
        b(
            i as f32 * 0.38,
            3.32,
            -2.13,
            0.38,
            0.52,
            1.65,
            if i % 2 == 0 { CORAL } else { MILK },
        );
    }
    b(0., 4.65, -2.72, 4.1, 1.93, 0.5, 0xffc458);
    b(0., 4.65, -2.41, 3.92, 1.73, 0.21, 0x332344);
    for i in 0..4 {
        heart((i as f32 - 1.5) * 0.93, 4.39, -2.2, 0.161, g.hearts > i);
    }
    // Boardwalk
    for i in 0..15 {
        b(
            0.,
            0.39,
            1.4 + i as f32 * 0.63,
            5.65,
            0.5,
            0.6,
            if i % 2 == 0 { 0xf59a68 } else { 0xffb979 },
        );
    }
    for s in SIDES {
        for i in 0..4 {
            let z = 1.65 + i as f32 * 2.74;
            b(s * 2.81, 0.38, z, 0.42, 1.32, 0.42, 0xab4c54);
            b(s * 2.81, 1., z, 0.5, 0.16, 0.5, MILK);
        }
    }
}

fn kevin(offset: f32, hat: u32, y: f32, z: f32, t: f32, hide: bool, win: bool) {
    let b = |x: f32, y, z, w, h, d, c| crate::b(offset + x, y, z, w, h, d, c);
    let neon = |x: f32, y, z, w, h, c| crate::neon(offset + x, y, z, w, h, c);

    let y = y + 0.05 * (t * 5.).sin();
    let skin = 0x52e5a1;
    // Shell and pale rim, flippers paddle independently.
    b(0., y + 0.58, z, 2.36, 0.4, 2.35, 0x228479);
    b(0., y + 0.75, z, 2.56, 0.21, 2.45, 0xffe777);
    b(0., y + 1.09, z, 2.15, 0.52, 2.12, 0x088976);
    b(0., y + 1.45, z, 1.53, 0.27, 1.42, 0x13b26d);
    for s in SIDES {
        let p = (t * 7.).sin() * s;
        b(
            s * 0.75,
            y + 0.27,
            z - 0.68 + p * 0.26,
            0.64,
            0.48,
            0.83,
            skin,
        );
        unsafe {
            box_yaw(
                offset + s * 1.23,
                y + 0.46 + p * 0.15,
                z + 0.68,
                1.06,
                0.35,
                0.61,
                skin,
                0.,
                s * 0.62,
            );
        }
    }
    if hide {
        return;
    }
    let z = z + 1.18;
    let y = y + 1.24;
    b(0., y, z, 1.86, 1.38, 1.52, skin);
    b(0., y + 0.65, z, 1.5, 0.27, 1.23, MINT);
    b(0., y - 0.24, z + 0.6, 1.68, 0.64, 0.58, 0xa1f59a);
    b(0., y - 0.44, z + 0.9, 0.49, 0.082, 0.04, INK);
    for s in SIDES {
        b(s * 0.28, y - 0.37, z + 0.9, 0.09, 0.13, 0.05, INK);
        b(s * 0.15, y - 0.1, z + 0.91, 0.08, 0.09, 0.05, 0x239976);
        b(s * 0.72, y - 0.22, z + 0.91, 0.32, 0.15, 0.05, ROSE);
        let open = t % 3.8 > 0.14 && !win;
        b(
            s * 0.56,
            y + 0.26,
            z + 0.78,
            0.3,
            if open { 0.45 } else { 0.09 },
            0.12,
            INK,
        );
        if open {
            neon(s * 0.56 - 0.05, y + 0.36, z + 0.86, 0.11, 0.13, MILK);
        }
    }
    // Hotel lampshade, complete with a dangling pull chain.
    let y = y + (2.2 - t * 2.8).max(0.);
    for i in 0..4 {
        let w = 2.24 - i as f32 * 0.23;
        b(
            0.,
            y + 0.83 + i as f32 * 0.23,
            z,
            w,
            0.25,
            w * 0.79,
            if i == 0 { CORAL } else { hat },
        );
    }
    b(0., y + 1.71, z, 0.48, 0.15, 0.48, CORAL);
    b(1.04, y + 0.42, z + 0.66, 0.06, 0.86, 0.06, INK);
    b(1.04, y, z + 0.66, 0.22, 0.22, 0.22, GOLD);
}
fn gull(g: &Game, s: f32) {
    let active = g.side as f32 == s;
    let flash = active && g.shot != 0;
    let t = g.clock;
    let bounce = if flash && g.shot == 1 {
        (g.age * 3.7).min(3.141593).sin()
    } else {
        0.
    };
    let x = s * (6.25 + bounce * 1.7);
    let y = 0.66 + (t * 2.9 + s).sin() * 0.13 + bounce * 3.1;
    let z = 6.;
    for i in 0..3 {
        b(
            x,
            y - 0.39 + i as f32 * 0.23,
            z,
            3.,
            0.24,
            2.64,
            if i == 1 { MILK } else { CORAL },
        );
    }
    b(x, y + 0.8, z, 1.73, 1.3, 1.74, MILK);
    b(x, y + 1.89, z, 1.42, 1.17, 1.38, 0xfffaf1);
    b(x - s * 0.81, y + 1.73, z + 0.36, 0.95, 0.34, 0.65, GOLD);
    for d in SIDES {
        b(x + d * 0.35, y + 2.04, z + 0.71, 0.18, 0.27, 0.09, INK);
        b(
            x + d * 1.,
            y + 0.96 + bounce * 0.7,
            z,
            0.42 + bounce,
            0.66,
            1.29,
            0x9e9cc2,
        );
    }
    b(x + 0.13, y + 2.56, z - 0.18, 0.24, 0.31, 0.36, MILK);
    let x = x - 0.74 * s;
    let y = y + if active { 1.23 } else { 0.56 };
    b(x, y, z + 1.08, 2.15, 1.24, 0.6, INK);
    b(x, y + 0.66, z + 1.08, 0.82, 0.28, 0.52, INK);
    b(x, y, z + 1.44, 1.05, 1.05, 0.32, 0xadabe0);
    b(x, y, z + 1.67, 0.83, 0.83, 0.31, 0x191733);
    b(x - 0.1, y + 0.13, z + 1.85, 0.37, 0.33, 0.06, 0x457bb1);
    neon(x - 0.23, y + 0.26, z + 1.9, 0.16, 0.15, MILK);
    if active && !flash {
        let a = 1. - g.age / g.deadline();
        neon(x + 0.69, y + 0.32, z + 1.49, 0.25, 0.25, CORAL);
        let h = y + 2.76 + (t * 7.).cos() * 0.2;
        for n in 0..4 {
            let k = n as f32;
            b(x, h + k * 0.18, z + 0.83, 0.61 + k * 0.39, 0.42, 0.13, INK);
        }
        for n in 0..4 {
            let k = n as f32;
            neon(
                x,
                h + k * 0.18,
                z + 1.,
                0.32 + k * 0.38,
                0.195,
                if a > 0.25 { 0xffa318 } else { CORAL },
            );
        }
        for i in 0..10 {
            let f = i as f32 * 0.1;
            let k = (f + t * 0.9) % 1.;
            if k < 0.52 || g.shade != g.side {
                neon(x * (1. - k), y + 0.2 * k, z + 0.28, 0.23, 0.095, 0xff3654);
            }
        }
    } else if flash && g.age < 0.15 {
        neon(x, y, z + 2., 2.1, 0.37, MILK);
        neon(x, y, z + 2., 0.37, 2.1, MILK);
    }
    if active {
        // The little amber lens samples early. Its print never controls the doors.
        b(x - 0.79 * s, y + 0.39, z + 1.47, 0.47, 0.47, 0.21, GOLD);
        b(x - 0.79 * s, y + 0.39, z + 1.62, 0.25, 0.25, 0.11, INK);
        if flash {
            let x = s * 6.14;
            photo(x - s * 1.27, 5.28, GOLD, g.early, g.room);
            photo(
                x + s * 1.27,
                5.28,
                if g.shot > 0 { MINT } else { CORAL },
                g.shot,
                g.room,
            );
        }
    }
}
fn photo(x: f32, y: f32, rim: u32, outcome: i32, room: i32) {
    b(x, y, 8., 2.38, 2.68, 0.16, rim);
    b(x, y + 0.12, 8.12, 2.1, 2.1, 0.1, INK);
    if outcome < 0 {
        b(x, y, 8.24, 1.26, 1., 0.11, MINT);
        for d in SIDES {
            b(x + d * 0.33, y, 8.33, 0.2, 0.24, 0.06, INK);
        }
        b(x, y + 0.52, 8.29, 1.58, 0.21, 0.06, CORAL);
        b(
            x,
            y + 0.82,
            8.29,
            1.18,
            0.39,
            0.06,
            if room < 0 { GOLD } else { BLUE },
        );
    } else {
        for i in -2..3 {
            b(
                x + i as f32 * 0.35,
                y + 0.14,
                8.28,
                0.35,
                1.7 - (i as f32).abs() * 0.32,
                0.13,
                if i % 2 == 0 { CORAL } else { MILK },
            );
        }
    }
}
fn parasol(s: f32, open: bool) {
    let x = s * 3.34;
    b(x, 1.37, 5.98, 0.14, 2.84, 0.14, 0x9c4450);
    let r = if open { 1. } else { 0.19 };
    for j in -6..7 {
        let i = j as f32;
        let d = (44. - i * i).sqrt();
        b(
            x + i * 0.25 * r,
            2.12,
            6.1,
            0.26 * r,
            d * 0.5,
            0.4 + d * 0.12 * r,
            if (j + 6) / 2 % 2 == 0 { CORAL } else { MILK },
        );
    }
    b(x, 2.12, 6.84, 0.39, 0.39, 0.32, GOLD);
}
fn scene(g: &Game) {
    let t = g.clock;
    shore(t);
    hotel(g);
    for s in SIDES {
        gull(g, s);
        parasol(s, g.shade as f32 == s);
    }
    let win = g.hearts == 4;
    let progress = if win { (g.age / 1.25).min(1.) } else { 0. };
    let z = 8.2 - 4. * t.min(1.) - progress * 5.;
    let hop = if win {
        3.8 * (progress * TAU * 0.5).sin()
    } else {
        0.28 * (t * 6.).sin().abs()
    };
    kevin(
        progress * g.room as f32 * 1.03,
        if g.room < 0 { GOLD } else { BLUE },
        0.68 + hop,
        z,
        t,
        g.shot < 0,
        win,
    );
    if (win || g.shot < 0) && g.age > 0.65 {
        // Replay curl above the end of the pier.
        let y = 1.25 + (t * 5.).sin() * 0.1;
        for i in 0..19 {
            let a = i as f32 * 0.27 - 2.5;
            neon(a.cos() * 0.68, y + a.sin() * 0.68, 9.9, 0.22, 0.22, MILK);
        }
        for i in 0..4 {
            let d = i as f32;
            neon(
                -0.68 + d * 0.14,
                y + 0.28 + d * 0.16,
                9.95,
                0.8 - d * 0.18,
                0.17,
                MILK,
            );
        }
    }
    if win {
        for i in 0..96 {
            let k = i as f32;
            let a = k * 2.4;
            let f = (g.age * 0.65 + k * 0.04) % 1.;
            b(
                a.cos() * f * 10.,
                1. + f * (26. - 26. * f),
                a.sin() * f * 6.,
                0.21,
                0.32,
                0.11,
                [GOLD, BLUE, CORAL, MINT][i % 4],
            );
        }
        heart(0., 3.66, -0.39, 0.32, true);
    }
}
