//! Offline only. Regenerate the transparent body and wheel sheets with the ignored bake test.
use crate::physics::{Car, PX};

use std::f32::consts::TAU;
type P = [f32; 3];
type Ink = u32;
const BLACK: Ink = 0x171628;
const RUBBER: Ink = 0x232737;
const GRAPHITE: Ink = 0x414759;
const GLASS: Ink = 0x293950;
const SKY: Ink = 0x9ebad2;
const WHITE: Ink = 0xfff6ea;
const SILVER: Ink = 0xc6d3db;
const GOLD: Ink = 0xffbc32;
const RED: Ink = 0xf32934;
const BLUE: Ink = 0x193fa6;
const NAVY: Ink = 0x1e2850;
const GREEN: Ink = 0x058458;
const YELLOW: Ink = 0xffec39;
const N: usize = 384;
const MID: f32 = N as f32 / 2.;
const SHADOW: Ink = 1;
fn shade(c: Ink, k: u32) -> Ink {
    (((c & 0xff00ff) * k >> 8) & 0xff00ff) | (((c & 0xff00) * k >> 8) & 0xff00)
}
struct Design {
    // x, half breadth, centre deck height, fender crown
    hull: &'static [[i16; 4]],
    // x, half breadth at glazing, sill height, top half breadth, roof height
    glass: &'static [[i16; 5]],
    axle: f32,
    radius: f32,
    sill: f32,
    base: Ink,
}
const CARS: [Design; crate::physics::CARS.len()] = [
    Design {
        // Stratos, short wheelbase and visor
        hull: &[
            [-33, 13, 13, 13],
            [-31, 16, 14, 14],
            [-24, 17, 14, 16],
            [-18, 16, 13, 15],
            [-9, 14, 12, 13],
            [1, 14, 11, 12],
            [13, 14, 10, 12],
            [20, 16, 10, 13],
            [26, 15, 9, 12],
            [31, 13, 7, 9],
            [34, 10, 6, 7],
        ],
        glass: &[
            [-18, 12, 13, 10, 14],
            [-13, 14, 13, 10, 20],
            [-9, 14, 12, 11, 21],
            [0, 14, 11, 11, 21],
            [6, 13, 11, 10, 20],
            [16, 11, 10, 9, 11],
        ],
        axle: 19.,
        radius: 5.7,
        sill: 3.,
        base: WHITE,
    },
    Design {
        // Evo VI
        hull: &[
            [-38, 13, 15, 15],
            [-36, 15, 16, 16],
            [-29, 15, 16, 16],
            [-23, 16, 16, 16],
            [-16, 15, 15, 15],
            [-10, 15, 15, 15],
            [10, 15, 14, 14],
            [18, 16, 14, 15],
            [24, 16, 14, 15],
            [31, 15, 13, 14],
            [36, 14, 12, 13],
            [38, 12, 11, 12],
        ],
        glass: &[
            [-27, 13, 16, 11, 16],
            [-17, 14, 16, 11, 24],
            [-11, 14, 15, 11, 25],
            [1, 14, 15, 11, 25],
            [6, 14, 14, 11, 24],
            [18, 13, 14, 12, 14],
        ],
        axle: 22.,
        radius: 5.8,
        sill: 3.,
        base: RED,
    },
    Design {
        // Impreza WRC98
        hull: &[
            [-37, 11, 15, 14],
            [-35, 14, 15, 15],
            [-30, 15, 15, 15],
            [-24, 16, 15, 16],
            [-17, 16, 14, 15],
            [-9, 15, 14, 14],
            [10, 15, 13, 14],
            [19, 16, 13, 15],
            [24, 16, 13, 15],
            [31, 15, 12, 14],
            [35, 14, 11, 12],
            [37, 11, 10, 11],
        ],
        glass: &[
            [-28, 12, 15, 10, 15],
            [-21, 14, 15, 11, 20],
            [-14, 14, 14, 11, 23],
            [-6, 14, 14, 11, 24],
            [4, 14, 14, 11, 23],
            [16, 13, 13, 12, 14],
        ],
        axle: 22.,
        radius: 5.8,
        sill: 3.,
        base: BLUE,
    },
    Design {
        // Celica ST205
        hull: &[
            [-38, 9, 13, 12],
            [-36, 13, 14, 14],
            [-31, 15, 15, 15],
            [-24, 16, 15, 16],
            [-17, 16, 14, 15],
            [-8, 14, 13, 13],
            [7, 14, 12, 13],
            [18, 15, 12, 14],
            [23, 16, 12, 14],
            [30, 15, 11, 13],
            [35, 13, 10, 12],
            [38, 9, 8, 9],
        ],
        glass: &[
            [-32, 11, 15, 9, 15],
            [-23, 13, 15, 10, 18],
            [-13, 14, 14, 10, 22],
            [-6, 14, 13, 10, 23],
            [2, 14, 13, 10, 22],
            [8, 14, 12, 11, 20],
            [19, 11, 12, 10, 12],
        ],
        axle: 22.,
        radius: 5.8,
        sill: 3.,
        base: WHITE,
    },
    Design {
        // 911, narrow waist, tall round wings flanking the dropped nose
        hull: &[
            [-36, 10, 13, 13],
            [-33, 14, 14, 15],
            [-28, 16, 14, 16],
            [-22, 17, 15, 17],
            [-17, 16, 15, 16],
            [-12, 14, 14, 15],
            [-5, 13, 14, 14],
            [6, 13, 14, 14],
            [13, 14, 13, 15],
            [20, 15, 12, 16],
            [27, 15, 10, 17],
            [31, 14, 9, 16],
            [33, 14, 9, 16],
            [35, 13, 9, 15],
            [36, 13, 8, 10],
        ],
        glass: &[
            [-26, 10, 14, 8, 15],
            [-20, 12, 15, 9, 18],
            [-14, 13, 15, 10, 22],
            [-8, 13, 14, 10, 24],
            [-2, 13, 14, 10, 24],
            [4, 13, 14, 10, 23],
            [14, 13, 13, 11, 14],
        ],
        axle: 20.,
        radius: 6.25,
        sill: 5.,
        base: WHITE,
    },
    Design {
        // Integrale Evo. Short, tapered roof and a raked hatch between
        // the box flares. The beltline sits below the tops of the wings.
        hull: &[
            [-34, 14, 13, 13],
            [-32, 16, 13, 14],
            [-28, 17, 14, 15],
            [-21, 17, 14, 15],
            [-15, 16, 14, 15],
            [-11, 14, 14, 14],
            [11, 14, 13, 14],
            [15, 16, 13, 15],
            [23, 17, 13, 15],
            [29, 16, 13, 15],
            [33, 15, 12, 14],
            [35, 14, 12, 13],
        ],
        glass: &[
            [-33, 14, 13, 13, 13],
            [-23, 13, 14, 11, 22],
            [-15, 14, 14, 11, 23],
            [4, 14, 13, 11, 23],
            [16, 13, 13, 12, 14],
        ],
        axle: 21.,
        radius: 5.8,
        sill: 2.65,
        base: WHITE,
    },
    // 037. Flat nose, broad rear clamshell and a shallow flying buttress.
    Design {
        hull: &[
            [-37, 14, 13, 14],
            [-34, 16, 14, 15],
            [-26, 17, 14, 16],
            [-21, 17, 14, 16],
            [-15, 16, 13, 14],
            [-9, 14, 12, 13],
            [9, 14, 11, 12],
            [17, 15, 11, 13],
            [23, 16, 10, 14],
            [30, 16, 9, 13],
            [34, 15, 9, 12],
            [37, 13, 9, 11],
        ],
        glass: &[
            [-26, 11, 14, 10, 14],
            [-14, 13, 14, 10, 20],
            [-8, 14, 13, 10, 21],
            [3, 14, 12, 10, 21],
            [8, 13, 12, 10, 20],
            [17, 11, 11, 10, 12],
        ],
        axle: 21.5,
        radius: 5.7,
        sill: 3.,
        base: WHITE,
    },
    // S1 E2. Short wheelbase, boxed arches and a very long bonnet.
    Design {
        hull: &[
            [-36, 15, 16, 16],
            [-34, 17, 17, 17],
            [-26, 18, 17, 17],
            [-17, 18, 16, 17],
            [-13, 17, 15, 16],
            [-10, 14, 15, 15],
            [9, 14, 14, 14],
            [13, 17, 14, 15],
            [17, 18, 14, 16],
            [25, 18, 14, 16],
            [30, 16, 13, 15],
            [35, 15, 13, 13],
            [37, 14, 12, 12],
        ],
        glass: &[
            [-30, 13, 16, 11, 17],
            [-16, 14, 16, 11, 23],
            [-11, 14, 15, 11, 24],
            [3, 14, 15, 11, 24],
            [14, 13, 14, 12, 14],
        ],
        axle: 19.,
        radius: 6.,
        sill: 2.5,
        base: WHITE,
    },
    // 205 T16. Rising waist, squared tail and large air boxes on the hips.
    Design {
        hull: &[
            [-32, 13, 15, 15],
            [-30, 16, 16, 17],
            [-23, 17, 16, 18],
            [-19, 17, 16, 18],
            [-14, 16, 15, 16],
            [-10, 14, 14, 14],
            [10, 14, 13, 13],
            [15, 16, 13, 14],
            [21, 16, 13, 15],
            [28, 16, 12, 14],
            [31, 14, 12, 13],
            [33, 12, 11, 12],
        ],
        glass: &[
            [-31, 13, 15, 11, 16],
            [-26, 14, 16, 11, 24],
            [-14, 14, 15, 11, 25],
            [3, 14, 14, 11, 24],
            [14, 13, 13, 12, 13],
        ],
        axle: 21.,
        radius: 5.9,
        sill: 3.,
        base: WHITE,
    },
    // Delta S4. Twin intake towers frame the slanted rear clamshell.
    Design {
        hull: &[
            [-34, 16, 16, 16],
            [-31, 17, 16, 17],
            [-25, 17, 17, 18],
            [-18, 17, 17, 18],
            [-13, 17, 16, 17],
            [-9, 14, 14, 14],
            [10, 14, 14, 14],
            [16, 16, 14, 15],
            [21, 17, 14, 16],
            [27, 16, 13, 15],
            [32, 16, 13, 14],
            [35, 14, 12, 13],
        ],
        glass: &[
            [-34, 15, 16, 13, 16],
            [-25, 14, 16, 12, 25],
            [-13, 14, 15, 12, 25],
            [5, 14, 14, 12, 25],
            [16, 13, 14, 12, 14],
        ],
        axle: 21.,
        radius: 6.,
        sill: 3.,
        base: WHITE,
    },
    // RS200. Teardrop cabin, arched rear spoiler and low round nose.
    Design {
        hull: &[
            [-34, 11, 14, 14],
            [-32, 14, 14, 15],
            [-27, 16, 14, 16],
            [-21, 17, 14, 16],
            [-15, 16, 13, 14],
            [-9, 14, 12, 13],
            [7, 14, 11, 12],
            [16, 15, 11, 13],
            [21, 16, 11, 14],
            [28, 15, 10, 13],
            [32, 13, 9, 12],
            [35, 10, 7, 8],
        ],
        glass: &[
            [-28, 11, 14, 9, 15],
            [-19, 13, 14, 10, 18],
            [-12, 14, 13, 10, 22],
            [-5, 14, 13, 10, 23],
            [3, 14, 12, 10, 22],
            [9, 13, 12, 10, 19],
            [17, 11, 11, 10, 12],
        ],
        axle: 21.,
        radius: 5.7,
        sill: 3.,
        base: WHITE,
    },
    // 6R4. Upright windscreen, short overhangs, flared rear quarters.
    Design {
        hull: &[
            [-30, 13, 15, 15],
            [-28, 16, 16, 16],
            [-24, 18, 16, 17],
            [-17, 18, 15, 17],
            [-14, 17, 15, 16],
            [-9, 14, 14, 14],
            [10, 14, 14, 14],
            [14, 17, 13, 15],
            [20, 18, 13, 15],
            [26, 17, 12, 14],
            [29, 15, 12, 13],
            [31, 13, 12, 13],
        ],
        glass: &[
            [-29, 13, 15, 11, 15],
            [-25, 14, 15, 12, 25],
            [-17, 14, 15, 12, 26],
            [6, 14, 14, 12, 26],
            [14, 13, 14, 12, 14],
        ],
        axle: 19.8,
        radius: 5.8,
        sill: 3.,
        base: WHITE,
    },
    // GR YARIS RALLY1
    Design {
        hull: &[
            [-34, 13, 16, 16],
            [-30, 17, 17, 17],
            [-22, 17, 17, 17],
            [-15, 16, 16, 16],
            [-8, 15, 15, 16],
            [7, 15, 15, 16],
            [15, 16, 14, 15],
            [22, 17, 14, 16],
            [29, 16, 13, 15],
            [34, 13, 11, 13],
        ],
        glass: &[
            [-33, 12, 16, 11, 17],
            [-22, 14, 16, 11, 24],
            [-15, 14, 15, 12, 25],
            [-6, 14, 15, 12, 25],
            [4, 14, 15, 11, 24],
            [16, 13, 14, 11, 15],
        ],
        axle: 21.3,
        radius: 5.86,
        sill: 3.2,
        base: WHITE,
    },
    // i20 N RALLY1
    Design {
        hull: &[
            [-36, 13, 17, 17],
            [-32, 17, 18, 18],
            [-22, 17, 18, 18],
            [-15, 16, 16, 16],
            [-8, 16, 15, 16],
            [7, 16, 15, 16],
            [15, 16, 14, 15],
            [22, 17, 13, 15],
            [29, 16, 12, 14],
            [36, 13, 10, 12],
        ],
        glass: &[
            [-35, 12, 17, 11, 18],
            [-23, 14, 16, 11, 24],
            [-15, 14, 15, 12, 25],
            [-6, 14, 15, 12, 25],
            [4, 14, 15, 11, 24],
            [16, 13, 14, 11, 15],
        ],
        axle: 21.6,
        radius: 5.86,
        sill: 3.2,
        base: 0x83c5ea,
    },
    // PUMA RALLY1
    Design {
        hull: &[
            [-35, 13, 17, 17],
            [-31, 17, 18, 18],
            [-22, 17, 18, 18],
            [-15, 16, 16, 16],
            [-8, 15, 15, 16],
            [7, 15, 15, 16],
            [15, 16, 14, 15],
            [22, 17, 15, 17],
            [29, 16, 14, 16],
            [35, 13, 12, 14],
        ],
        glass: &[
            [-34, 12, 17, 11, 18],
            [-21, 14, 16, 11, 25],
            [-15, 14, 15, 12, 26],
            [-6, 14, 15, 12, 26],
            [1, 14, 15, 11, 25],
            [18, 13, 14, 11, 15],
        ],
        axle: 21.4,
        radius: 5.86,
        sill: 3.2,
        base: 0x392981,
    },
    // FABIA RS RALLY2
    Design {
        hull: &[
            [-35, 13, 16, 16],
            [-31, 16, 17, 17],
            [-22, 16, 17, 17],
            [-15, 15, 16, 16],
            [-8, 14, 15, 16],
            [7, 14, 15, 16],
            [15, 15, 14, 15],
            [22, 16, 14, 15],
            [29, 15, 13, 14],
            [35, 13, 11, 12],
        ],
        glass: &[
            [-34, 12, 16, 11, 17],
            [-23, 14, 16, 11, 24],
            [-15, 14, 15, 12, 25],
            [-6, 14, 15, 12, 25],
            [4, 14, 15, 11, 24],
            [16, 13, 14, 11, 15],
        ],
        axle: 21.0,
        radius: 5.86,
        sill: 3.2,
        base: 0x72dd34,
    },
    // C3 RALLY2
    Design {
        hull: &[
            [-33, 13, 16, 16],
            [-29, 16, 17, 17],
            [-22, 16, 17, 17],
            [-15, 15, 16, 16],
            [-8, 15, 15, 16],
            [7, 15, 15, 16],
            [15, 15, 14, 15],
            [22, 16, 15, 16],
            [29, 15, 14, 15],
            [33, 13, 12, 13],
        ],
        glass: &[
            [-32, 12, 16, 11, 17],
            [-22, 14, 16, 11, 25],
            [-15, 14, 15, 12, 26],
            [-6, 14, 15, 12, 26],
            [4, 14, 15, 11, 25],
            [18, 13, 14, 11, 15],
        ],
        axle: 20.8,
        radius: 5.86,
        sill: 3.2,
        base: RED,
    },
    // POLO GTI R5
    Design {
        hull: &[
            [-34, 13, 15, 15],
            [-30, 16, 16, 16],
            [-22, 16, 16, 16],
            [-15, 15, 16, 16],
            [-8, 14, 15, 16],
            [7, 14, 15, 16],
            [15, 15, 14, 15],
            [22, 16, 14, 15],
            [29, 15, 13, 14],
            [34, 13, 11, 12],
        ],
        glass: &[
            [-33, 12, 15, 11, 16],
            [-23, 14, 16, 11, 24],
            [-15, 14, 15, 12, 25],
            [-6, 14, 15, 12, 25],
            [4, 14, 15, 11, 24],
            [16, 13, 14, 11, 15],
        ],
        axle: 20.9,
        radius: 5.86,
        sill: 3.2,
        base: WHITE,
    },
    // 2006 production saloon. Deep boot, high shoulder and long bonnet.
    Design {
        hull: &[
            [-38, 13, 15, 14],
            [-36, 15, 16, 16],
            [-30, 15, 16, 16],
            [-23, 16, 16, 16],
            [-16, 15, 15, 15],
            [-9, 15, 15, 15],
            [10, 15, 14, 15],
            [18, 16, 14, 15],
            [24, 16, 14, 15],
            [31, 16, 13, 15],
            [36, 15, 12, 14],
            [38, 12, 11, 12],
        ],
        glass: &[
            [-28, 13, 16, 12, 16],
            [-16, 14, 15, 11, 24],
            [-10, 14, 15, 11, 25],
            [2, 14, 14, 11, 25],
            [6, 14, 14, 11, 24],
            [19, 13, 14, 12, 14],
        ],
        axle: 22.6,
        radius: 5.9,
        sill: 3.,
        base: RED,
    },
    // Hawkeye. Rounder roof and short, stepped rear deck.
    Design {
        hull: &[
            [-37, 12, 14, 14],
            [-34, 15, 15, 16],
            [-28, 16, 15, 16],
            [-22, 17, 15, 16],
            [-16, 16, 15, 16],
            [-10, 15, 14, 15],
            [11, 15, 14, 14],
            [17, 16, 13, 15],
            [23, 17, 13, 16],
            [30, 16, 13, 15],
            [35, 15, 12, 13],
            [37, 11, 11, 11],
        ],
        glass: &[
            [-28, 13, 15, 12, 15],
            [-18, 14, 15, 11, 23],
            [-10, 14, 14, 11, 25],
            [1, 14, 14, 11, 24],
            [6, 14, 14, 11, 23],
            [18, 13, 13, 12, 14],
        ],
        axle: 22.,
        radius: 6.,
        sill: 3.,
        base: BLUE,
    },
    // Mk2 wide hatch. Upper corner lamps and a long arched windscreen.
    Design {
        hull: &[
            [-35, 13, 15, 15],
            [-32, 16, 16, 16],
            [-27, 17, 16, 17],
            [-20, 17, 16, 17],
            [-14, 16, 15, 15],
            [-9, 15, 15, 15],
            [10, 15, 14, 14],
            [16, 16, 14, 15],
            [22, 17, 14, 16],
            [28, 17, 14, 15],
            [34, 15, 13, 14],
            [36, 11, 12, 12],
        ],
        glass: &[
            [-34, 14, 16, 13, 16],
            [-24, 14, 16, 12, 25],
            [-12, 14, 15, 12, 26],
            [2, 14, 14, 11, 25],
            [19, 13, 14, 12, 14],
        ],
        axle: 21.8,
        radius: 6.,
        sill: 3.,
        base: WHITE,
    },
    // Rounded French fastback with a small ledge under the rear glass.
    Design {
        hull: &[
            [-35, 11, 13, 13],
            [-33, 15, 14, 15],
            [-27, 16, 15, 16],
            [-21, 17, 15, 16],
            [-15, 16, 15, 15],
            [-10, 15, 14, 14],
            [9, 15, 14, 14],
            [15, 16, 13, 15],
            [22, 17, 13, 15],
            [28, 16, 12, 14],
            [34, 14, 11, 13],
            [36, 10, 10, 11],
        ],
        glass: &[
            [-32, 13, 15, 12, 15],
            [-19, 14, 15, 11, 22],
            [-11, 14, 14, 11, 24],
            [2, 14, 14, 11, 23],
            [18, 13, 13, 11, 13],
        ],
        axle: 21.,
        radius: 5.85,
        sill: 3.,
        base: RED,
    },
    // Low hardtop, high boot, small glazed area and a rounded prow.
    Design {
        hull: &[
            [-37, 11, 14, 14],
            [-35, 15, 16, 16],
            [-28, 16, 16, 16],
            [-21, 17, 16, 17],
            [-16, 16, 15, 16],
            [-10, 15, 15, 15],
            [11, 15, 14, 15],
            [16, 16, 14, 15],
            [22, 17, 14, 16],
            [30, 16, 12, 14],
            [35, 14, 11, 13],
            [37, 9, 10, 11],
        ],
        glass: &[
            [-26, 13, 16, 11, 16],
            [-14, 14, 15, 11, 22],
            [-8, 14, 15, 11, 23],
            [0, 14, 14, 11, 23],
            [20, 13, 14, 12, 14],
        ],
        axle: 21.6,
        radius: 5.9,
        sill: 2.8,
        base: SILVER,
    },
    // Short Mk1 hatch with a flat roof and upright side glass.
    Design {
        hull: &[
            [-33, 13, 15, 15],
            [-31, 15, 15, 16],
            [-26, 16, 15, 16],
            [-21, 17, 15, 16],
            [-15, 16, 15, 15],
            [-10, 14, 15, 15],
            [9, 14, 14, 14],
            [16, 16, 14, 15],
            [21, 16, 14, 15],
            [28, 16, 13, 15],
            [32, 15, 13, 14],
            [34, 13, 12, 12],
        ],
        glass: &[
            [-32, 14, 15, 12, 15],
            [-25, 14, 15, 11, 24],
            [-14, 14, 15, 11, 25],
            [4, 14, 14, 11, 25],
            [16, 13, 14, 12, 14],
        ],
        axle: 20.5,
        radius: 5.85,
        sill: 3.,
        base: WHITE,
    },
    // Three-box coupe with a short upright greenhouse and squared arches.
    Design {
        hull: &[
            [-37, 14, 14, 14],
            [-34, 15, 15, 15],
            [-27, 17, 15, 16],
            [-21, 17, 15, 16],
            [-14, 15, 15, 15],
            [-9, 14, 15, 15],
            [9, 14, 14, 14],
            [16, 16, 14, 15],
            [22, 17, 14, 15],
            [28, 16, 14, 15],
            [34, 15, 13, 14],
            [37, 14, 13, 13],
        ],
        glass: &[
            [-26, 13, 15, 12, 15],
            [-16, 14, 15, 11, 24],
            [-10, 14, 15, 11, 25],
            [5, 14, 14, 11, 25],
            [16, 13, 14, 12, 14],
        ],
        axle: 22.,
        radius: 5.7,
        sill: 3.,
        base: WHITE,
    },
    // Raid coupe with high fenders, low bonnet and a long tapered rear screen.
    Design {
        hull: &[
            [-36, 11, 15, 15],
            [-33, 15, 16, 16],
            [-27, 17, 16, 17],
            [-20, 18, 16, 17],
            [-14, 16, 15, 16],
            [-9, 14, 15, 15],
            [5, 14, 14, 15],
            [13, 15, 14, 16],
            [20, 16, 13, 17],
            [26, 16, 12, 16],
            [30, 15, 11, 15],
            [33, 14, 10, 14],
            [35, 13, 10, 14],
            [37, 13, 10, 10],
        ],
        glass: &[
            [-30, 12, 16, 10, 16],
            [-23, 13, 16, 10, 18],
            [-13, 14, 15, 10, 24],
            [-7, 14, 15, 10, 25],
            [2, 14, 15, 10, 24],
            [7, 14, 14, 11, 21],
            [16, 13, 14, 12, 14],
        ],
        axle: 20.,
        radius: 6.5,
        sill: 4.7,
        base: WHITE,
    },
];
#[derive(Clone, Copy)]
enum Paint {
    Flat(Ink),
    Deck(u32),
    Side(u32),
    End(bool),
    Window(bool),
    Screen(bool),
    Roof,
    Wheel(f32, Ink),
}
#[derive(Clone, Copy)]
struct Vertex {
    pixel: P,
    local: P,
}
struct Sprite {
    id: usize,
    spec: &'static Design,
    sin: f32,
    cos: f32,
    squash: f32,
    up: f32,
    plane: P,
    coachwork: bool,
    lenses: bool,
    tails: bool,
    panels: [f32; 4],
    part: u8,
    tags: Vec<u8>,
    pixels: Vec<(f32, Ink)>,
}
// Cubic profiles pass through the individual styling stations. Tangents
// are limited at extrema so a short overhang cannot overshoot the wheel arch.
fn curve<const K: usize>(profile: &[[i16; K]], k: usize, t: f32) -> [f32; K] {
    let [a, b, c, d] = [
        k.saturating_sub(1),
        k,
        k + 1,
        (k + 2).min(profile.len() - 1),
    ]
    .map(|j| profile[j].map(f32::from));
    let span = c[0] - b[0];
    std::array::from_fn(|i| {
        if i == 0 {
            return b[i] + span * t;
        }
        let slope = |l: [f32; K], m: [f32; K], r: [f32; K]| {
            if (m[i] - l[i]) * (r[i] - m[i]) < 0. {
                0.
            } else {
                (r[i] - l[i]) / (r[0] - l[0]) * span
            }
        };
        b[i] + (c[i] - b[i]) * t * t * (3. - 2. * t)
            + t * (1. - t) * ((1. - t) * slope(a, b, c) - t * slope(b, c, d))
    })
}
fn blend(a: Ink, b: Ink, amount: f32) -> Ink {
    let k = (amount.clamp(0., 1.) * 255.) as u32;
    shade(a, 256 - k) + shade(b, k)
}
impl Sprite {
    fn new(id: usize, yaw: f32, squash: f32) -> Self {
        let (sin, cos) = yaw.sin_cos();
        Self {
            id,
            spec: &CARS[id],
            sin,
            cos,
            squash,
            up: (1. - squash * squash).sqrt(),
            plane: [0.; 3],
            coachwork: false,
            lenses: true,
            tails: true,
            panels: [0.; 4],
            part: 0,
            tags: vec![0; N * N],
            pixels: vec![(-1e5, 0); N * N],
        }
    }
    fn project(&self, [x, y, z]: P, local: P) -> Vertex {
        let [nose, tail, left, right] = self.panels;
        let crush = if x > 0. { nose } else { tail } * ((x.abs() - 18.) / 16.).clamp(0., 1.);
        let dent = if y < 0. { left } else { right }
            * ((y.abs() - 9.) / 6.).max(0.)
            * (1. - x.abs() / 28.).max(0.);
        let x = x - x.signum() * crush * (7. - 0.16 * y.abs());
        let y = y - y.signum() * dent * 4.;
        let z = z + crush * (if z > 10. { 3.2 - 0.18 * y } else { -1. }) - dent * 1.6;
        let mut x = x;
        if self.coachwork {
            // Wrap the bumpers, headlights and beltline around the corners.
            let round = [
                2.1, 1.85, 2.4, 3.15, 3.3, 1.15, 1.9, 1.1, 1.7, 1.12, 3.15, 1.35, 2.4, 2., 3., 1.7,
                2.36, 1.52, 1.56, 1.95, 2.14, 2.8, 3.45, 1.92, 1.28, 3.78,
            ][self.id];
            x -= x.signum()
                * ((x.abs() - 23.) / 11.).clamp(0., 1.)
                * (y.abs() / 15.).powi(3)
                * if x > 0. && matches!(self.id, 4 | 25) {
                    1.38
                } else {
                    round
                };
        }
        let h = x * self.sin + y * self.cos;
        let z = z + self.plane[0] + x * self.plane[1] + y * self.plane[2];
        Vertex {
            pixel: [
                MID + 4. * (x * self.cos - y * self.sin),
                MID + 4. * (h * self.squash - z * self.up),
                h * self.up + z * self.squash,
            ],
            local,
        }
    }
    fn panel(&mut self, p: [P; 4], mat: Paint) {
        self.face(p, p, mat);
    }
    fn face(&mut self, p: [P; 4], uv: [P; 4], mat: Paint) {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| self.project(p[i], uv[i]));
        self.triangle(a, b, c, mat);
        self.triangle(c, d, a, mat);
    }
    fn triangle(&mut self, a: Vertex, b: Vertex, c: Vertex, mat: Paint) {
        let [x, y, z] = a.pixel;
        let dx = b.pixel[0] - x;
        let dy = b.pixel[1] - y;
        let ex = c.pixel[0] - x;
        let ey = c.pixel[1] - y;
        let det = dx * ey - dy * ex;
        if det.abs() < 0.0001 {
            return;
        }
        let bounds = |i: usize| {
            let v = a.pixel[i];
            let w = b.pixel[i];
            let t = c.pixel[i];
            (v.min(w).min(t).floor() as usize)..(v.max(w).max(t).ceil() as usize).min(N)
        };
        for j in bounds(1) {
            for i in bounds(0) {
                let u = i as f32 + 0.5 - x;
                let v = j as f32 + 0.5 - y;
                let r = (u * ey - v * ex) / det;
                let s = (v * dx - u * dy) / det;
                let t = 1. - r - s;
                if r.min(s).min(t) < -0.00001 {
                    continue;
                }
                let k = j * N + i;
                let depth = z * t + b.pixel[2] * r + c.pixel[2] * s;
                if self.pixels[k].0 > depth + 0.001 {
                    continue;
                }
                let pos = [0, 1, 2].map(|q| a.local[q] * t + b.local[q] * r + c.local[q] * s);
                let mut col = self.ink(mat, pos);
                if col > SHADOW {
                    col = self.finish(mat, pos, col);
                }
                if col != 0 {
                    self.pixels[k] = (depth, col);
                    self.tags[k] = self.part;
                }
            }
        }
    }
    fn block(&mut self, [x, y, z]: P, [l, w, h]: P, c: Ink) {
        // Soft trailing edges on the air boxes, mirrors and aerofoils.
        let r = (l.min(w) * 0.46).min(1.35);
        let ring = |k: usize, top: bool| {
            let (dx, dy) = [
                (1., 0.72),
                (0.72, 1.),
                (-0.72, 1.),
                (-1., 0.72),
                (-1., -0.72),
                (-0.72, -1.),
                (0.72, -1.),
                (1., -0.72),
            ][k];
            let u: f32 = dx;
            let v: f32 = dy;
            let taper = if top { h.min(3.) * 0.1 } else { 0. };
            [
                x + u.signum() * (l - (1. - u.abs()) * r * 3. - taper),
                y + v.signum() * (w - (1. - v.abs()) * r * 3. - taper),
                z + if top { h } else { 0. },
            ]
        };
        for k in 0..8 {
            let j = (k + 1) % 8;
            let a = ring(k, true);
            let b = ring(j, true);
            self.panel(
                [ring(k, false), ring(j, false), b, a],
                Paint::Flat(shade(c, [184, 170, 155, 145, 168, 202, 225, 199][k])),
            );
            self.panel([[x, y, z + h], a, b, b], Paint::Flat(c));
        }
    }

    // Half-unit panel seams, wheel rims and paint damage stay attached to
    // vehicle coordinates instead of flickering as the sprite turns.
    fn finish(&self, m: Paint, [x, y, z]: P, c: Ink) -> Ink {
        let a = y.abs();
        let [front, rear, left, right] = self.panels;
        let end = if x > 0. { front } else { rear };
        let side = if y < 0. { left } else { right };
        let wear = (end * ((x.abs() - 16.) / 15.).clamp(0., 1.))
            .max(side * ((a - 9.) / 4.5).clamp(0., 1.));
        if wear > 0.015 && z > 3. {
            // Fixed dents with a dark core, exposed metal on the lip and
            // localized scrape lines along the door or across the bumper.
            let noise =
                (x * 2.7 + y * 1.17 + z * 0.68).sin() + (x * 0.48 - y * 2.2 + z * 2.03).cos();
            let ding = (x.abs() - 32.).hypot((y - 4.) * 0.89) + noise;
            if end > 0.14 && ding < end * 11. && z < 16. {
                if ding > end * 11. - 0.8 {
                    return SILVER;
                }
                return if noise > 0.65 { GRAPHITE } else { RUBBER };
            }
            if matches!(m, Paint::Side(_)) && (z - 8. + x * 0.09 + noise * 0.42).abs() < wear * 4.5
            {
                return if noise > 0.6 { SILVER } else { 0x53463f };
            }
            if matches!(m, Paint::End(_) | Paint::Flat(_)) && z < 14. && wear > 0.25 && y > -1. {
                return RUBBER;
            }
            if wear > 0.45 && matches!(m, Paint::Window(_)) && (z - x * 0.48).rem_euclid(5.) < 0.44
            {
                return SILVER;
            }
        }
        if end > 0.55 && matches!(m, Paint::Screen(_)) && (a - 3.).abs() < 4. {
            let u = y - 3.;
            let v = z - 18.;
            if u.hypot(v) < 3.8 && ((v.atan2(u) * 3.5).sin() * u.hypot(v)).abs() < 0.45 {
                return SILVER;
            }
        }
        // Lens paint shares the exact depth and silhouette of the front skin.
        if self.lenses && matches!(m, Paint::End(true) | Paint::Deck(_)) && x > 23. {
            if let Some(glass) = self.headlight(x, a, z) {
                return glass;
            }
        }
        if self.tails && x < -24. {
            if let Some(col) = self.rear_lens(m, x, a, z) {
                return col;
            }
        }
        // Sample in body space before projection so the letters turn with the
        // vehicle. Damage above still exposes the metal under the vinyl.
        use crate::livery::{plate, Mark::*};
        let decal = match m {
            Paint::Screen(true) if a < 9. => {
                let top = self.spec.glass[2][4] as f32;
                plate(self.id, Make, -y / 17., (top - z - 0.94) / 2.75)
            }
            Paint::Roof => {
                // Place the rally plate on flat sheet metal away from roof scoops.
                let (at, len) = [
                    (-8., 8.4),
                    (-7.3, 10.),
                    (-8.6, 9.7),
                    (-5.4, 10.6),
                    (-2.2, 10.4),
                    (-9., 11.),
                    (-5.8, 10.),
                    (-6.5, 11.),
                    (-9.8, 11.),
                    (-18.5, 10.),
                    (-0.94, 7.1),
                    (-18.5, 10.),
                    (-14.4, 11.),
                    (-14.4, 11.),
                    (-14.1, 10.8),
                    (-14.4, 11.),
                    (-14.4, 11.),
                    (-14.4, 11.),
                    (-12.25, 8.),
                    (-13., 9.2),
                    (-15., 11.),
                    (-13.45, 9.9),
                    (-11., 6.5),
                    (-15., 11.),
                    (-5.1, 11.),
                    (-2.1, 8.15),
                ][self.id];
                let width = match self.id {
                    4 | 25 => 15.8,
                    0 | 24 => 12.2,
                    _ => 8.4,
                };
                crate::livery::entry(self.id, y / width, (at - x) / len)
            }
            Paint::Deck(_) if x > 19. && a < 8. => {
                let centre = match self.id {
                    2 | 3 | 19 => 28.2,
                    7 => 29.5,
                    0 | 8 | 11 | 12..=17 => 24.,
                    _ => 26.,
                };
                plate(self.id, Energy, -y / 14.2, (x - centre) / 5.5)
            }
            Paint::Deck(_) if x < -23. && a < 7. && !matches!(self.id, 4 | 25) => {
                let at = self.spec.hull[0][0] as f32 + 3.55;
                plate(self.id, Tyre, y / 13., (at - x) / 3.85)
            }
            Paint::End(false) if a < 6. && z < 7. => {
                plate(self.id, Oil, y / 10.8, (self.spec.sill + 1.98 - z) / 2.39)
            }
            Paint::End(true) if a < 2.1 && self.id < 24 => {
                plate(self.id, Badge, -y / 3.3, (9.8 - z) / 3.)
            }
            Paint::Flat(_) if self.id == 9 && x < -31.8 && z > 25. => {
                plate(self.id, Make, y / 22., (27. - z) / 3.2)
            }
            Paint::End(false) if a < 7. && z > 10. && !matches!(self.id, 4 | 9 | 25) => {
                plate(self.id, Make, y / 12.4, (11.65 - z) / 2.7)
            }
            Paint::Side(_) if x.abs() < 13. => {
                let wide = matches!(self.id, 4 | 25);
                let centre = if wide { 0.3 } else { 2. };
                let span = if wide {
                    13.4
                } else if matches!(self.id, 0 | 24) {
                    9.7
                } else {
                    7.8
                };
                let bottom = if wide { 6.1 } else { 5.4 };
                let u = (x - centre) * y.signum() / span;
                let v = (bottom + 3.86 - z) / 7.72;
                let (rear, space) = if wide { (-9.67, 4.65) } else { (-7., 8.4) };
                let front = if wide { 9.9 } else { 8.91 };
                crate::livery::entry(self.id, u, v)
                    .or_else(|| {
                        plate(
                            self.id,
                            Sponsor,
                            (x - rear) * y.signum() / space,
                            (10.19 - z) / 3.02,
                        )
                    })
                    .or_else(|| {
                        plate(
                            self.id,
                            Oil,
                            (x - rear) * y.signum() / space,
                            (7.25 - z) / 2.28,
                        )
                    })
                    .or_else(|| {
                        plate(
                            self.id,
                            Tyre,
                            (x - front) * y.signum() / if wide { 4.8 } else { 5.3 },
                            (10.3 - z) / 2.82,
                        )
                    })
            }
            _ => None,
        };
        if let Some(colour) = decal {
            return colour;
        }
        match m {
            Paint::Side(_) => {
                let d = self.spec;
                let arch = (x.abs() - d.axle).hypot((z - d.radius).max(0.)) - d.radius;
                if arch < 0.88 {
                    return RUBBER;
                }
                if arch < 1.22 {
                    return shade(c, 116);
                }
                if arch < 1.81 {
                    return shade(d.base, if z > d.radius + 3. { 249 } else { 171 });
                }
                if (x - 11.3).abs() < 0.31 || (x + 10.3).abs() < 0.35 || z < d.sill + 0.65 {
                    return shade(c, 136);
                }
                if (x + 8.1).abs() < 1.45 && (z - 12.65).abs() < 0.37 {
                    return BLACK;
                }
                if z < d.sill + 2. && (x * 2.5 + z * 3.).sin() > 0.72 {
                    return 0x997453;
                }
            }
            Paint::Deck(_) if self.id == 4 => {
                if x > 12. && x < 32. && (a - 7.53).abs() < 0.32 {
                    return 0x5a5965;
                }
                if x > 13. && a > 8. && a < 9. {
                    return shade(WHITE, 220);
                }
                if x < -13. && (a - 10.).abs() < 0.77 {
                    return 0x9ca8b6;
                }
                if a > 11. && a < 12.5 && x.abs() > 15. {
                    return blend(c, WHITE, 0.68);
                }
            }
            Paint::Deck(_) => {
                match self.id {
                    0 if x > 14. && x < 26. && a < 9. => {
                        return if (x * 2.7).sin() > 0. && x < 18. {
                            BLACK
                        } else if (y - 3. + (x - 18.) * 0.62).abs() < 1.6 {
                            RED
                        } else {
                            0x155345
                        }
                    }
                    1 if x > 14. && x < 33. && (a - 10. + (x - 23.) * 0.19).abs() < 1.1 => {
                        return WHITE
                    }
                    7 if x > 13. && x < 26. && a > 9. && a < 12. => {
                        return if (x * 1.6).sin() > 0. { GOLD } else { RUBBER }
                    }
                    _ => {}
                }
                if x > 16. && x < 31. && (a - 8.5).abs() < 0.28 {
                    return shade(c, 168);
                }
                if (x - 28.5).hypot(a - 7.9) < 0.64 {
                    return GRAPHITE;
                }
                if self.id < 12
                    && x > 17.
                    && x < 21.
                    && a < 7.
                    && !matches!(self.id, 2 | 3 | 4 | 8 | 10)
                    && (x * 1.9).sin() > 0.15
                {
                    return RUBBER;
                }
                if a > 12. && x.abs() > 14. && z > 12. && (a - 13.25).abs() < 0.4 {
                    return shade(WHITE, 235);
                }
            }
            Paint::Roof => {
                if a > 7.5 {
                    return shade(c, 221);
                }
                if a > 5. && a < 6. && y < 0. {
                    return blend(c, WHITE, 0.22);
                }
            }
            Paint::Screen(front_view) => {
                if front_view && z < 17. && z > 14. && (z - 15.6 - y * 0.094).abs() < 0.34 {
                    return BLACK;
                }
                if !front_view && matches!(self.id, 5 | 9) {
                    let s4 = self.id == 9;
                    let edge = (if s4 { 11.5 } else { 12.2 }) - (z - 16.) * 0.18 - a;
                    if edge < -0.75 {
                        return shade(WHITE, 200);
                    }
                    if edge < 0.
                        || (s4 && (z < 16.4 || z > 24.7))
                        || (!s4 && (z < 14.25 || z > 21.7))
                    {
                        return BLACK;
                    }
                    if s4 {
                        // Perspex engine cover. Twin banks of slots with a
                        // clear centre spine, framed by the white buttresses.
                        if (1.1..9.3).contains(&a) && z < 22.7 {
                            return if (z * 0.7).fract() < 0.67 {
                                BLACK
                            } else {
                                0x586579
                            };
                        }
                    } else {
                        if (z - 15.6 - y * 0.12).abs() < 0.38 && (-3.0..9.6).contains(&y) {
                            return BLACK;
                        }
                        if (a - (z - 17.6).abs() * 1.85).abs() < 0.44 {
                            return 0x737e90;
                        }
                    }
                    return if (y + z * 0.51 - 6.).abs() < 1.7 {
                        0x536887
                    } else if z > 21. {
                        0x303c57
                    } else {
                        0x202437
                    };
                }
                if !front_view && self.id >= 6 && (a - (z - 19.).abs() * 2.2).abs() < 0.45 {
                    return 0x96a8b7;
                }
                if c == GLASS || c == SKY || c == 0x6886a0 {
                    if a > 9.1 || (front_view && z < 15.6) {
                        return BLACK;
                    }
                    if !front_view && self.id == 4 && z < 16.8 {
                        return if (x * 3.3).sin() > 0. {
                            GRAPHITE
                        } else {
                            BLACK
                        };
                    }
                    if front_view && z < 18. && (y - 0.72 * z + 15.).abs() < 0.45 {
                        return SILVER;
                    }
                    let sky = (0.44 + (z - 18.) * 0.085).clamp(0., 1.);
                    let sweep = (1. - ((y + z * 0.56 + self.sin * 2. - 7.) * 0.21).abs()).max(0.);
                    let reflection = (y + z * 0.50 + self.sin * 1.7 - 7.5).abs();
                    let light = if reflection < 0.7 {
                        0.33
                    } else if reflection < 2.6 {
                        0.13
                    } else {
                        0.
                    };
                    let mut glass = blend(0x151728, 0x485779, sky * 0.78);
                    if front_view && z < 19.2 && (a - 4.9).hypot(z - 16.) < 2.6 {
                        glass = blend(glass, 0xa7b0bf, 0.28);
                    }
                    if !front_view && self.id == 4 && z < 18.6 {
                        return if (x * 2.7).sin() > 0. {
                            GRAPHITE
                        } else {
                            BLACK
                        };
                    }
                    return blend(glass, 0xb7d8ff, light + sweep * 0.41);
                }
                if z > 16. && z < 21. && (y - 0.8 * z + 11.).abs() < 0.37 {
                    return 0xc3deea;
                }
            }
            Paint::Window(false) => {
                if (12..24).contains(&self.id) {
                    // Narrow sail panels, door pillars and small orange crew numbers.
                    let pillar = if self.id == 12 { -8. } else { -4. };
                    if (x - pillar + (z - 17.) * 0.2).abs() < 0.69 || (x + 18.5).abs() < 0.54 {
                        return BLACK;
                    }
                    if x < -13.1 && x > -16.9 && z > 18. && z < 22. {
                        let j = if y > 0. {
                            (x + 16.9) as usize
                        } else {
                            (-13.1 - x) as usize
                        };
                        let row = ((22. - z) as usize).min(3);
                        let numbers = [
                            [2, 6, 2, 7],
                            [7, 5, 7, 7],
                            [5, 5, 7, 1],
                            [7, 4, 3, 7],
                            [7, 4, 7, 7],
                            [7, 1, 2, 2],
                            [7, 7, 1, 7],
                            [7, 4, 7, 7],
                            [7, 3, 1, 7],
                            [2, 6, 2, 7],
                            [7, 1, 2, 2],
                            [7, 4, 7, 7],
                        ];
                        if j < 3 && numbers[self.id - 12][row] & (4 >> j) != 0 {
                            return 0xff8b1d;
                        }
                    }
                }
                if z < 15.65 {
                    return BLACK;
                }
                if z < 16.15 {
                    return SILVER;
                }
                if c == GLASS || c == 0x172337 || c == SKY || c == 0x59748b {
                    let glint = (1. - (x * 0.32 + z * 0.18 + self.cos * 2. - 2.4).abs()).max(0.);
                    return blend(0x121b29, 0x8db7d0, (z - 15.) * 0.027 + glint * 0.35);
                }
                if x < -3. && (z + x * 0.68 - 12.).abs() < 0.4 {
                    return 0x788da0;
                }
            }
            Paint::Wheel(spin, _) => {
                let r = x.hypot(y) / self.spec.radius;
                if r < 0.09 {
                    return SILVER;
                }
                if r < 0.24 && ((y.atan2(x) + spin) * 5.).sin() > 0.26 {
                    return BLACK;
                }
                if r > 0.62 && r < 0.68 {
                    return SILVER;
                }
                if r > 0.83 && r < 0.91 && y > 1. {
                    return GRAPHITE;
                }
            }
            _ => {}
        }
        c
    }
    fn ink(&self, m: Paint, [x, y, z]: P) -> Ink {
        let i = self.id;
        let a = y.abs();
        let spec = self.spec;
        let base = spec.base;
        let f = x > 0.;
        let stripe = |t: f32| {
            if t < 1.6 {
                NAVY
            } else if t < 2.8 {
                0x32acf0
            } else if t < 4.2 {
                RED
            } else {
                WHITE
            }
        };
        match m {
            Paint::Flat(c) => c,
            Paint::Deck(light) | Paint::Side(light) => {
                let side = matches!(m, Paint::Side(_));
                let dx = (x.abs() - spec.axle).abs();
                let arch = dx.hypot((z - spec.radius).max(0.)) - spec.radius;
                if side && arch < 0.7 {
                    return 0;
                }
                let mut c = match i {
                    24 | 25 => self.legend_paint(x, y, z, side),
                    18..=23 => self.period_paint(x, y, z, side),
                    12..=17 => self.modern_paint(x, y, z, side),
                    0 => {
                        if side {
                            if x < -5. && z > 7. + (x + 24.) * 0.25 {
                                GREEN
                            } else if z < 6. || x > 24. {
                                RED
                            } else {
                                WHITE
                            }
                        } else if x < -14. && a < 10. {
                            if (x * 0.5).fract().abs() < 0.45 {
                                GRAPHITE
                            } else {
                                BLACK
                            }
                        } else if a < 3. {
                            RED
                        } else if a < 9. {
                            GREEN
                        } else {
                            WHITE
                        }
                    }
                    1 => {
                        if side && z < 5.5 {
                            WHITE
                        } else if side && (z - 11. - 0.045 * x).abs() < 1.6 {
                            if z < 11. + 0.045 * x {
                                BLACK
                            } else {
                                WHITE
                            }
                        } else if x < -25. && a < 9. {
                            WHITE
                        } else {
                            RED
                        }
                    }
                    2 => {
                        if side && (4.4..5.9).contains(&z) {
                            YELLOW
                        } else {
                            BLUE
                        }
                    }
                    3 => {
                        let band = if side {
                            z - 9. + (x + 7.) * 0.18
                        } else if f {
                            a - 0.045 * (x - 17.).powi(2) + 1.
                        } else {
                            a - 10. + (x + 24.) * 0.36
                        };
                        if band.abs() < 2.3 {
                            GREEN
                        } else if (band - 4.3).abs() < 1.45 {
                            RED
                        } else {
                            WHITE
                        }
                    }
                    4 => {
                        if side {
                            if z < 11. {
                                NAVY
                            } else if z < 12. {
                                GOLD
                            } else if z < 13.3 {
                                RED
                            } else {
                                WHITE
                            }
                        } else if x < -26. && a < 9. {
                            if (a * 0.45).fract() < 0.43 {
                                GRAPHITE
                            } else {
                                BLACK
                            }
                        } else if f && x > 13. && a < 7.8 {
                            WHITE
                        } else if f && x > 13. && (a - 8.).abs() < 1.0 {
                            if y > 0. {
                                0x8c9fb4
                            } else {
                                SILVER
                            }
                        } else if x < -13. && (a - 10.).abs() < 1.3 {
                            SILVER
                        } else {
                            WHITE
                        }
                    }
                    6 => {
                        if side && x < -11. && x > -16. && z > 7. {
                            BLACK
                        } else if !side && x < -22. && a < 9. {
                            if (x * 0.52).fract().abs() < 0.5 {
                                GRAPHITE
                            } else {
                                BLACK
                            }
                        } else if side {
                            stripe((z - 10. + x * 0.075).abs() * 1.7)
                        } else {
                            stripe((a - 11. + (x - 22.) * 0.12).abs() * 1.28)
                        }
                    }
                    7 => {
                        if side && (z < 7. || x < -12.) {
                            GOLD
                        } else if !side && a < 1.7 {
                            RED
                        } else if !side && a < 3.6 {
                            BLACK
                        } else if !side && a > 11. {
                            GOLD
                        } else if side && (x + z * 0.65 + 1.).abs() < 1.6 {
                            RED
                        } else {
                            WHITE
                        }
                    }
                    8 => {
                        let band = if side {
                            z - 9. + (x + 2.) * 0.28
                        } else {
                            y - 3. + (x - 27.) * 0.5
                        };
                        if side && x < -11. && z > 9. {
                            NAVY
                        } else if band.abs() < 1.2 {
                            RED
                        } else if (band + 2.3).abs() < 1.2 {
                            GOLD
                        } else if (band - 2.7).abs() < 1.6 {
                            BLUE
                        } else if (band - 5.3).abs() < 1.1 {
                            NAVY
                        } else {
                            WHITE
                        }
                    }
                    9 => {
                        if !side && x < -13. && a < 10. {
                            if (x * 0.53).fract().abs() < 0.51 {
                                RUBBER
                            } else {
                                GRAPHITE
                            }
                        } else if side && x < -5. {
                            stripe((x + 15. + (z - 10.) * 0.88).abs())
                        } else if side && x > 12. {
                            stripe((z - 12.).abs() * 1.4)
                        } else if side {
                            WHITE
                        } else {
                            stripe((a - 10. + (x - 20.) * 0.19).abs())
                        }
                    }
                    10 => {
                        if side && z < 7. || !side && x < -19. && a > 10. {
                            BLUE
                        } else if !side && x > 13. && a < 8. && a > 5. && x < 26. {
                            NAVY
                        } else if side && (z - 9. + x * 0.18).abs() < 1.5 {
                            0x48a8e8
                        } else {
                            WHITE
                        }
                    }
                    11 => {
                        let band = if side {
                            z - 8. + x * 0.18
                        } else {
                            y - 4. + (x - 22.) * 0.6
                        };
                        if band.abs() < 2. {
                            0x27a4cd
                        } else if band < -2. && side || (band + 4.).abs() < 2. {
                            NAVY
                        } else if !side && x > 17. && a > 10. {
                            BLUE
                        } else {
                            WHITE
                        }
                    }
                    _ => {
                        if side {
                            stripe((z - 12. - x * 0.12).abs() * 1.35)
                        } else {
                            stripe((a - 9. + (x - 22.) * 0.14).abs())
                        }
                    }
                };
                if side {
                    if arch < 1.65 {
                        c = if i == 4 { BLACK } else { shade(base, 174) };
                    }
                    if z < spec.sill + 1. {
                        c = RUBBER;
                    }
                    if (1..=2).contains(&i) && (z - 13.).abs() < 0.48 {
                        c = shade(base, 145);
                    }
                    if x > -10. && x < -7. && (z - 13.).abs() < 0.65 {
                        c = BLACK;
                    }
                    if x < -11. && x > -13. && z > 6. && z < 11. {
                        c = if i == 0 { BLACK } else { GOLD };
                    }
                }
                let shaded = shade(c, light);
                if side {
                    let sheen = (1. - (z - 10.6 + x * 0.038).abs() * 0.72).max(0.);
                    blend(shaded, 0xf6e4c7, 0.14 * sheen)
                } else {
                    shaded
                }
            }
            Paint::End(front) => {
                let bottom = z - spec.sill;
                if bottom < 1. {
                    return RUBBER;
                }
                if !front {
                    return self.tail(y, z);
                }
                self.fascia(a, z)
            }
            Paint::Roof => match i {
                24 | 25 => WHITE,
                18..=23 => self.period_paint(x, y, z, false),
                12..=17 => self.modern_paint(x, y, z, false),
                0 => {
                    if a < 3. {
                        RED
                    } else if a < 8. {
                        GREEN
                    } else {
                        WHITE
                    }
                }
                1 => {
                    if a < 8. && x < -6. && x > -12. {
                        WHITE
                    } else {
                        RED
                    }
                }
                2 => BLUE,
                3 | 4 => WHITE,
                5 => {
                    if a > 8.1 {
                        stripe((a - 10.).abs() * 1.75)
                    } else {
                        WHITE
                    }
                }
                6 => {
                    if a < 1.1 && x < -5. {
                        RED
                    } else {
                        WHITE
                    }
                }
                7 => {
                    if a < 1.7 {
                        RED
                    } else if a < 3.6 {
                        BLACK
                    } else {
                        WHITE
                    }
                }
                8 => match (y + 5. + x * 0.53).floor() as i32 {
                    0..=1 => GOLD,
                    2..=3 => RED,
                    4..=6 => BLUE,
                    7..=8 => NAVY,
                    _ => WHITE,
                },
                9 => {
                    if x < -10. {
                        stripe((a - 9.).abs() * 1.5)
                    } else {
                        WHITE
                    }
                }
                10 => {
                    if a > 7. {
                        BLUE
                    } else {
                        WHITE
                    }
                }
                11 => {
                    if y < -3. {
                        if y > -6. {
                            0x30aadd
                        } else {
                            NAVY
                        }
                    } else {
                        WHITE
                    }
                }
                _ => stripe((a - 8.).abs()),
            },
            Paint::Window(pillar) => {
                if i == 5 && x < -19. {
                    // Tapered quarter glass. Leave a substantial painted C pillar.
                    if x < -28. + (z - 14.) * 0.94 || z > 21.2 {
                        return shade(WHITE, 209);
                    }
                    if x < -26.9 + (z - 14.) * 0.94 {
                        return BLACK;
                    }
                }
                if pillar {
                    return if i == 4 && x > -20. && z < 20. {
                        GLASS
                    } else {
                        shade(base, 201)
                    };
                }
                if (x + [
                    9., 4., 8., 9., 8., 5., 8., 6., 6., 7., 8., 5., 4., 5., 4., 4., 4., 5., 4., 4.,
                    7., 8., 8., 4., 6., 8.,
                ][i])
                    .abs()
                    < 0.84
                    || (i == 5 && (x + 19.).abs() < 1.)
                {
                    return BLACK;
                }
                if z < 15.2 {
                    return BLACK;
                }
                let band = (x + z * 0.52).rem_euclid(24.);
                if band < 3.4 {
                    0x59748b
                } else if band < 5. {
                    SKY
                } else if z > 20. {
                    GLASS
                } else {
                    0x172337
                }
            }
            Paint::Screen(front) => {
                if a > 10.7 {
                    return shade(base, 220);
                }
                if a > 9.65 {
                    return BLACK;
                }
                let top = [
                    21., 25., 24., 23., 24., 23., 21., 24., 25., 25., 23., 26., 25., 25., 26., 25.,
                    26., 25., 25., 25., 26., 24., 23., 25., 25., 25.,
                ][i];
                if front && z > top - 2.5 && i != 0 && i != 4 {
                    return if i == 2 { YELLOW } else { WHITE };
                }
                if !front && i == 3 && (a - (z - 18.5).abs() * 2.2).abs() < 0.8 {
                    return SILVER;
                }
                if z < 15.5 && i != 0 {
                    return BLACK;
                }
                let reflection = y + z * 0.61 - 6.;
                if (1.0..4.5).contains(&reflection) {
                    SKY
                } else if (0.0..6.5).contains(&reflection) || reflection > 15. {
                    0x6886a0
                } else if (a - 5.).abs() < 2.4 && z < 19. {
                    BLACK
                } else {
                    GLASS
                }
            }
            Paint::Wheel(spin, metal) => {
                let r = x.hypot(y) / spec.radius;
                if r > 1. {
                    return 0;
                }
                if r > 0.81 {
                    return if y > 1. { RUBBER } else { 0x0b0e18 };
                }
                if r > 0.70 {
                    return BLACK;
                }
                if r > 0.57 {
                    return if y > 0. { metal } else { shade(metal, 173) };
                }
                if r < 0.18 {
                    return GRAPHITE;
                }
                if ((y.atan2(x) + spin)
                    * [
                        5., 8., 6., 6., 5., 9., 9., 6., 8., 9., 5., 6., 10., 8., 9., 8., 10., 8.,
                        8., 6., 9., 10., 9., 8., 11., 7.,
                    ][i])
                    .cos()
                    < -0.07
                {
                    RUBBER
                } else {
                    metal
                }
            }
        }
    }

    fn body(&mut self) {
        let d = self.spec;
        for s in [-1., 1.] {
            let id = self.id;
            let soft = [
                0.78, 0.55, 0.8, 1., 1., 0.28, 0.74, 0.32, 0.52, 0.36, 1., 0.46, 0.68, 0.6, 0.96,
                0.5, 0.9, 0.52, 0.58, 0.77, 0.81, 0.94, 1., 0.52, 0.27, 1.,
            ][id];
            let section = |[x, w, h, t]: [f32; 4]| {
                let hump = (1. - ((x.abs() - d.axle) / 9.).powi(2)).max(0.);
                let flare = [
                    0.94, 0.68, 0.79, 0.81, 0.96, 0.35, 0.76, 0.28, 0.67, 0.4, 0.77, 0.32, 1.,
                    0.95, 0.93, 0.72, 0.7, 0.66, 0.58, 0.8, 0.87, 0.93, 0.84, 0.66, 0.55, 1.,
                ][id]
                    * hump
                    * hump;
                let t = t + flare * 1.16;
                let w = w + flare * 0.62;
                let shoulder = if id == 4 && x > 13. {
                    5.9
                } else {
                    1.65 + soft * 3.75
                };
                // Carry the round fender tops into the two sloping light recesses.
                let crown = if matches!(id, 4 | 25) {
                    0.37 * ((x - 24.) / 8.).clamp(0., 1.)
                } else {
                    0.
                };
                let side = |u: f32, z: f32| [x, s * u, z];
                [
                    side(0., h + 0.38),
                    side((w - shoulder) * 0.61, h + 0.24),
                    side(w - shoulder - crown * 2.7, h - 0.19),
                    side(
                        w - shoulder * 0.64 - crown * 3.1,
                        h * (0.38 - crown) + t * (0.62 + crown),
                    ),
                    side(w - shoulder * 0.33 - crown * 1.63, t - 0.12),
                    side(w - 0.49 - crown * 0.52, t - 0.68 + crown),
                    side(w, t - 1.6),
                    side(w + flare * 0.2, t - 2.6),
                    side(w - 0.21 + flare * 0.6, d.sill + 3.1),
                    side(w - 0.55, d.sill + 1.25),
                    side(w - 1.46, d.sill),
                ]
            };
            for k in 0..d.hull.len() - 1 {
                let mut a = section(curve(d.hull, k, 0.));
                for j in 1..=4 {
                    let b = section(curve(d.hull, k, j as f32 / 4.));
                    let slope = (a[0][2] - b[0][2]) / (b[0][0] - a[0][0]);
                    let gleam = (slope * self.sin * 26.).clamp(-24., 14.) as i32;
                    let light = if s < 0. { 13 } else { 0 };
                    let deck = |l: i32| Paint::Deck((l + gleam).clamp(128, 256) as u32);
                    let mats = [
                        deck(247),
                        deck(237),
                        deck(216),
                        deck(255),
                        deck(232 + light),
                        deck(193 + light),
                        Paint::Side(193 + light as u32),
                        Paint::Side(183 + light as u32),
                        Paint::Side(151),
                        Paint::Side(104),
                    ];
                    for (n, m) in mats.into_iter().enumerate() {
                        self.panel([a[n], b[n], b[n + 1], a[n + 1]], m);
                    }
                    a = b;
                }
            }
            for row in [d.hull[0], *d.hull.last().unwrap()] {
                let a = section(row.map(f32::from));
                for j in 0..6 {
                    let down = |[x, y, _]: P| [x, y, d.sill];
                    self.panel(
                        [a[j], a[j + 1], down(a[j + 1]), down(a[j])],
                        Paint::End(row[0] > 0),
                    );
                }
            }
            // Compound-curved glazing. The centre of the roof is crowned,
            // the screen bows outward and the gutters tuck into the pillars.
            for k in 0..d.glass.len() - 1 {
                let rear = k < [
                    1, 1, 2, 2, 3, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2,
                ][id];
                let front = k
                    >= d.glass.len()
                        - [
                            3, 2, 2, 3, 2, 2, 3, 2, 2, 2, 3, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
                            2, 3,
                        ][id];
                let pillar = (k == 0 && id != 5) || (id == 0 && k == 1) || (id == 3 && k == 1);
                let top = if rear || front {
                    Paint::Screen(front)
                } else {
                    Paint::Roof
                };
                let pane = |[x, w, h, t, z]: [f32; 5]| {
                    let curve = (0.6 + soft * 1.06) * ((z - h) * 0.29).clamp(0., 1.);
                    let bow = curve * (x / 13.).clamp(-1., 1.);
                    let side = |u: f32, z: f32, dx: f32| [x + dx, u * s, z];
                    [
                        side(0., z + curve * 0.68, bow),
                        side(t * 0.56, z + curve * 0.49, bow * 0.73),
                        side(t - 1.25, z - 0.12, 0.),
                        side(t, z - 0.90, -bow * 0.24),
                        side(
                            w * 0.50 + t * 0.50 + curve * 0.46,
                            (z + h) * 0.50,
                            -bow * 0.23,
                        ),
                        side(w, h, -0.13 * bow),
                        side(w - 0.20, h - 0.8, 0.),
                        side(0., h - 0.8, 0.),
                    ]
                };
                let mut a = pane(curve(d.glass, k, 0.));
                for j in 1..=4 {
                    let b = pane(curve(d.glass, k, j as f32 / 4.));
                    let trim = if id == 0 { BLACK } else { shade(d.base, 212) };
                    for (n, m) in [
                        top,
                        top,
                        Paint::Flat(trim),
                        Paint::Window(pillar),
                        Paint::Window(pillar),
                        Paint::Flat(RUBBER),
                        Paint::Flat(BLACK),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        self.panel([a[n], a[n + 1], b[n + 1], b[n]], m);
                    }
                    a = b;
                }
            }
            let mirror = [
                10., 13., 13., 13., 10., 12., 11., 11., 11., 12., 10., 11., 11., 11., 12., 11.,
                12., 11., 12., 12., 13., 12., 13., 11., 12., 10.,
            ][self.id];
            self.block([mirror, s * 14., 14.], [0.8, 2., 1.], BLACK);
            self.block(
                [mirror, s * 16., 15.],
                [1.3, 1.3, 1.7],
                if self.id == 4 { WHITE } else { d.base },
            );
        }
        // Dark inner arch liners are recessed to allow wheel travel.
        self.block([0., 0., d.sill], [29., 10., 4.], BLACK);
        self.trim();
        self.accents();
    }
    // Unfold the quarter panel at the corner of the tailgate. The side
    // repeater is the outer end of the same lens, including the gasket.
    fn rear_lens(&self, m: Paint, x: f32, a: f32, z: f32) -> Option<Ink> {
        let i = self.id;
        let [cx, cz] = crate::race_art::REAR_LAMPS[i];
        let hull = self.spec.hull[0];
        let back = x - hull[0] as f32;
        let end = matches!(m, Paint::End(false));
        // The Mk2 hatch has a high, tapering lamp in the D pillar.
        // Follow the sloped backlight all the way up to the wing.
        if i == 20
            && !end
            && z > 14.45
            && z < 23.38
            && matches!(m, Paint::Deck(_) | Paint::Window(_) | Paint::Screen(false))
        {
            let rise = (z - 14.45) / 8.93;
            let inset = 10.12 + 1.5 * rise;
            if a > inset && back < 3.9 + 7.9 * rise {
                return Some(
                    if a < inset + 0.43 || rise > 0.95 || back > 3.32 + 7.9 * rise {
                        0x331627
                    } else if (0.32..0.51).contains(&rise) {
                        SILVER
                    } else if a < inset + 1.15 {
                        0xff503e
                    } else {
                        0xc9102c
                    },
                );
            }
        }
        // Half width, half height, return along the wing, slope.
        let (w, h, wrap, slope) = [
            (2.43, 2.43, 0., 0.),
            (3.77, 2.1, 3.8, 0.12),
            (2.93, 2.06, 5.1, 0.04),
            (2.61, 1.93, 5.7, 0.03),
            (2.34, 1.48, 5.9, 0.),
            (2.4, 2.82, 1.73, 0.04),
            (2.89, 2.09, 1.54, 0.),
            (4.7, 1.85, 1.31, 0.),
            (2.43, 2.53, 2.95, 0.02),
            (2.24, 3.68, 1.82, 0.),
            (3.83, 1.86, 3.17, 0.),
            (1.98, 3.06, 1.83, 0.),
            (3.18, 2.21, 4.76, 0.22),
            (3.1, 2.5, 4.53, 0.19),
            (3.48, 2.17, 5.41, 0.22),
            (3.64, 1.98, 4.05, 0.18),
            (2.63, 2.19, 3.58, 0.04),
            (3.34, 2.05, 3.9, 0.10),
            (3.96, 2.45, 3.79, 0.13),
            (3.1, 2.3, 4.08, 0.09),
            (1.73, 3.65, 3.28, 0.),
            (2.27, 2.19, 4.14, 0.19),
            (2.82, 2.34, 4.46, 0.2),
            (2.1, 2.95, 2.72, 0.),
            (4.39, 2.03, 1.61, 0.),
            (2.33, 1.52, 4.85, 0.03),
        ][i];
        let t = if end {
            0.
        } else {
            if wrap == 0. || back < 0. || back > wrap || a < hull[1] as f32 - 1.15 {
                return None;
            }
            match m {
                Paint::Side(_) | Paint::Deck(_) => (),
                Paint::Window(_) | Paint::Screen(false) if i == 20 => (),
                _ => return None,
            }
            back / wrap
        };
        let u = if end { (a - cx) / w } else { 0.93 + t * 0.6 };
        let taper = if matches!(i,1..=4|12..=19|21|22|25) {
            0.77
        } else {
            0.26
        };
        let v = (z
            - cz
            - (u.min(1.) * w * slope)
            - t * if matches!(i, 12..=17 | 21 | 22) {
                1.25
            } else {
                0.
            })
            / (h * (1. - t * taper));
        let inner = -u;
        let edge = if end && wrap == 0. {
            u.abs()
        } else {
            inner.max(t)
        };
        let top = v.abs();
        // Keep the characteristic continuous reflector under the engine lid.
        if end && matches!(i, 4 | 25) && u < -0.95 && top < 1. {
            return Some(if top > 0.8 {
                BLACK
            } else if v > 0.39 {
                0xd92d34
            } else if i == 25 {
                0xa51830
            } else {
                0x8e1227
            });
        }
        let shape = match i {
            0 => u.hypot(v),
            1 => top.max(inner - v * 0.21).max(t),
            3 | 14 | 16 | 22 => (edge.max(0.).powi(2) + top.powi(2))
                .sqrt()
                .max((edge + top) * 0.66),
            5 | 11 => top.max(edge + 0.28 * v.max(0.)).max(t),
            9 if end => top.max(u.abs() + 0.48 * v.max(0.) - 0.08),
            9 => top.max(t + 0.34 * v.max(0.)),
            12 => edge.max(top + 0.48 * inner.max(0.)).max(t),
            13 => edge.max(top + 0.73 * inner.max(0.)).max(t),
            15 | 17 => top.max(edge - 0.23 * v).max(t),
            18 | 19 => top.max(edge - 0.22 * v).max((inner - v) * 0.67).max(t),
            20 => top.max(edge + 0.42 * v.max(0.)),
            21 => top.max(edge + 0.48 * v.max(0.)),
            _ => edge.max(top),
        };
        if shape > 1. {
            return None;
        }
        if shape > 0.84 {
            return Some(0x301629);
        }
        let red = if v < -0.49 {
            0x98122a
        } else if v > 0.53 {
            0xff5746
        } else {
            0xe51530
        };
        let amber = if v > 0.54 { 0xffbb4a } else { 0xf27a1b };
        let clear = if v > 0. { 0xf7eed4 } else { 0xafbdca };
        let hot = 0xff412e;
        let dark = 0x6a1428;
        let ring = |d: f32| {
            if d < 0.2 {
                0xff8664
            } else if d < 0.48 {
                hot
            } else if d < 0.64 {
                red
            } else {
                dark
            }
        };
        let col = match i {
            0 => {
                if v > 0.25 {
                    amber
                } else if v > 0.11 {
                    dark
                } else {
                    ring(shape * 0.84)
                }
            }
            1 => {
                if v < -0.22 && u < 0.14 {
                    clear
                } else if u > 0.66 && v > 0.1 {
                    amber
                } else {
                    red
                }
            }
            2 => {
                if v > 0.04 {
                    if u > 0.05 {
                        amber
                    } else {
                        clear
                    }
                } else if v > -0.12 {
                    dark
                } else {
                    red
                }
            }
            3 => {
                if u > 0.77 {
                    amber
                } else {
                    ring(((u + 0.07) * 1.3).hypot(v))
                }
            }
            4 => {
                if u > 0.85 {
                    amber
                } else if u < -0.48 {
                    clear
                } else {
                    red
                }
            }
            5 => {
                if v > 0.27 {
                    if u < -0.33 {
                        clear
                    } else {
                        amber
                    }
                } else if v > 0.13 || (v + 0.46).abs() < 0.09 {
                    dark
                } else {
                    red
                }
            }
            6 => {
                if u > 0.41 {
                    amber
                } else if u < -0.38 {
                    clear
                } else {
                    red
                }
            }
            7 => {
                if u > 0.52 {
                    amber
                } else if u < -0.5 && v > 0. {
                    clear
                } else if (u + 0.45).abs() < 0.06 {
                    dark
                } else {
                    red
                }
            }
            8 => {
                if v > 0.34 {
                    amber
                } else if v > 0.12 {
                    BLACK
                } else if u < -0.23 && v < -0.3 {
                    clear
                } else {
                    red
                }
            }
            9 => {
                if v > 0.53 {
                    0xf55428
                } else if (v + 0.32).abs() < 0.065 {
                    dark
                } else {
                    red
                }
            }
            10 => {
                if u > 0.54 {
                    amber
                } else if u < -0.38 && v > 0.03 {
                    clear
                } else if v.abs() < 0.1 {
                    dark
                } else {
                    red
                }
            }
            11 => {
                if v > 0.28 {
                    amber
                } else if v < -0.44 {
                    clear
                } else {
                    red
                }
            }
            // LED outline, pointed Z, swept C, tapered wedge, twin cells and inset L.
            12 => {
                if v > 0.38 || u > 0.51 || v < -0.37 {
                    hot
                } else if v.abs() < 0.16 && u > -0.31 {
                    clear
                } else {
                    BLACK
                }
            }
            13 => {
                if v > 0.45 || (v + u * 0.78).abs() < 0.22 || (v < -0.45 && u > 0.) {
                    hot
                } else {
                    0x48162a
                }
            }
            14 => {
                if v.abs() > 0.37 || u > 0.34 {
                    red
                } else if v < 0. {
                    clear
                } else {
                    dark
                }
            }
            15 => {
                if v > 0.22 || u > 0.44 || v < -0.45 {
                    hot
                } else if u > -0.3 {
                    clear
                } else {
                    dark
                }
            }
            16 => {
                if v.abs() < 0.33 && (u.abs() - 0.39).abs() < 0.22 {
                    0x671027
                } else {
                    hot
                }
            }
            17 => {
                if v < -0.28 || u > 0.38 {
                    hot
                } else if v > 0.28 {
                    red
                } else {
                    clear
                }
            }
            18 => {
                if end {
                    ring(((u.abs() - 0.41) * 1.82).hypot(v))
                } else {
                    red
                }
            }
            19 => {
                if v > 0.34 {
                    clear
                } else if u < -0.48 {
                    red
                } else {
                    ring((u * 1.17).hypot(v + 0.2))
                }
            }
            20 => {
                if v > 0.17 && v < 0.46 || v < -0.52 {
                    clear
                } else {
                    red
                }
            }
            21 => {
                if v < -0.24 && u < 0.68 {
                    clear
                } else {
                    red
                }
            }
            22 => {
                if (v + 0.24).abs() < 0.19 && u < 0.42 {
                    clear
                } else if v > 0.1 {
                    hot
                } else {
                    red
                }
            }
            23 => {
                if v > -0.22 && v < 0.19 {
                    clear
                } else if v < -0.35 {
                    0xaf112c
                } else {
                    red
                }
            }
            24 => {
                if v > 0.05 && u < -0.22 {
                    clear
                } else if v > 0.05 && u > 0.31 {
                    amber
                } else if v.abs() < 0.1 {
                    dark
                } else {
                    red
                }
            }
            _ => {
                if u > 0.81 {
                    amber
                } else if v > 0.24 && u < -0.11 {
                    clear
                } else {
                    red
                }
            }
        };
        Some(if end { col } else { shade(col, 211) })
    }

    fn tail(&self, y: f32, z: f32) -> Ink {
        let a = y.abs();
        let i = self.id;
        let base = shade(self.spec.base, 200);
        let mesh = if (y * 3.1).cos() * (z * 3.1).sin() > 0.21 {
            0x484557
        } else {
            BLACK
        };
        let b = z - self.spec.sill;
        let plate = [
            6.5, 8., 8., 7., 7.4, 9., 7., 8., 8., 11.4, 7., 8., 8., 9., 9., 9., 8., 8., 8., 8., 9.,
            7., 8., 8., 8., 8.,
        ][i];
        if (z - plate).abs() < 1.46 && a < 4.2 {
            if a > 3.78 || (z - plate).abs() > 1.14 {
                return BLACK;
            }
            if (z - plate).abs() < 0.61 && (y * 5.).cos() > -0.21 {
                return RUBBER;
            }
            return if matches!(i, 0 | 1 | 4 | 5 | 6 | 9 | 24) {
                WHITE
            } else {
                GOLD
            };
        }
        if b < 1. {
            return BLACK;
        }
        match i {
            0 if z > 8. => mesh,
            0 => {
                if b < 2.5 {
                    RED
                } else {
                    GREEN
                }
            }
            3 | 10 if (8.5..12.7).contains(&z) => RUBBER,
            4 => {
                if z > 9.6 || a < 6.8 || (a - 8.5).abs() < 0.9 {
                    BLACK
                } else {
                    NAVY
                }
            }
            5 => {
                if z > 12.54 || z < 5. {
                    NAVY
                } else if z < 6.2 {
                    RUBBER
                } else {
                    shade(WHITE, 213)
                }
            }
            6 if z < 13.4 => mesh,
            7 if z > 14.1 || b < 3. => GOLD,
            7 if z > 10.2 || a > 7.5 => mesh,
            8 if (8.9..13.9).contains(&z) => mesh,
            9 => {
                if z < 8.9 {
                    mesh
                } else if z < 9.5 {
                    NAVY
                } else if z > 15.5 {
                    RED
                } else {
                    shade(WHITE, 217)
                }
            }
            10 if z < 8. => mesh,
            11 if z > 9. => mesh,
            12..=17 if z < 6.1 => RUBBER,
            12..=17 if z > 14.9 || i == 12 && z > 10. || i == 13 && (z - 14.9).abs() < 0.55 => {
                BLACK
            }
            18..=23 if z < 5.5 => RUBBER,
            18..=23 => [shade(RED, 185), BLUE, WHITE, BLUE, SILVER, GREEN][i - 18],
            24 if (6.2..7.8).contains(&z) => BLACK,
            25 => {
                if z > 14. && a < 10. {
                    mesh
                } else if z < 10. {
                    BLUE
                } else {
                    WHITE
                }
            }
            _ => base,
        }
    }
    fn accents(&mut self) {
        if self.id >= 12 {
            return;
        }
        let i = self.id;
        let base = self.spec.base;
        let tail = self.spec.hull[0][0] as f32;
        let front = self.spec.hull.last().unwrap()[0] as f32;
        for sign in [-1., 1.] {
            let part = |x, y: f32, z| [x, y * sign, z];
            match i {
                0 => {
                    self.block(part(-29., 10.4, 14.2), [3., 0.43, 1.1], WHITE);
                    for j in 0..6 {
                        self.block(
                            part(-26.8 + 1.68 * j as f32, 5., 14.8),
                            [0.37, 5., 0.28],
                            GRAPHITE,
                        );
                    }
                    self.block(part(32., 7.6, 4.2), [2., 5., 1.1], RED);
                }
                1 => {
                    self.block(part(38., 2.59, 9.7), [0.15, 2.01, 1.6], RUBBER);
                    for n in 0..3 {
                        self.block(
                            part(21.3 + n as f32 * 1.65, 4., 14.7),
                            [0.28, 2.25, 0.18],
                            0xa21c21,
                        );
                    }
                }
                2 => {
                    self.block(part(37., 2.59, 9.5), [0.14, 2.05, 1.45], BLACK);
                    self.block(part(37.4, 8.35, 4.3), [0.52, 4.1, 0.69], BLUE);
                }
                3 => {
                    self.block(part(25., 5.6, 12.7), [2.2, 0.59, 0.5], BLACK);
                    self.block(part(37.2, 4.8, 3.3), [1., 4.7, 1.], GREEN);
                }
                4 => {
                    self.block(part(35.4, 8.7, 7.4), [0.74, 3.15, 1.], BLACK);
                    self.block(part(-36., 5.6, 5.6), [0.95, 1.06, 3.5], RUBBER);
                }
                5 => {
                    self.block(part(35., 9.4, 6.03), [0.17, 1.94, 0.84], 0xffc859);
                    for j in 0..5 {
                        self.block(
                            part(18. + j as f32 * 1.25, 5.5, 14.72),
                            [0.38, 1.85, 0.36],
                            RUBBER,
                        );
                    }
                }
                6 => {
                    self.block(part(-13., 14.8, 10.4), [1.42, 0.67, 4.4], BLACK);
                    self.block(part(-36.9, 10.8, 4.1), [0.61, 3.2, 1.1], NAVY);
                    self.block(part(27., 4.1, 11.1), [2.8, 2.2, 0.49], BLACK);
                }
                7 => {
                    self.block(part(-27., 14., 17.7), [2.5, 1.52, 1.62], GOLD);
                    for n in 0..4 {
                        self.block(
                            part(17.5 + 2.25 * n as f32, 14.3, 16.5),
                            [0.63, 1.95, 0.41],
                            BLACK,
                        );
                    }
                    self.block(part(37.6, 11.7, 5.4), [0.79, 3.45, 1.75], BLACK);
                }
                8 => {
                    self.block(part(-20., 15.93, 15.9), [3.2, 0.5, 4.3], RUBBER);
                    for n in 0..4 {
                        self.block(
                            part(-22. + 1.47 * n as f32, 16.46, 16.2),
                            [0.35, 0.26, 3.45],
                            SILVER,
                        );
                    }
                }
                9 => {
                    self.block(part(-16., 16., 16.), [3.2, 0.41, 5.9], RUBBER);
                    for n in 0..4 {
                        self.block(
                            part(-16., 16.41, 16.7 + n as f32 * 1.12),
                            [3.22, 0.31, 0.27],
                            NAVY,
                        );
                    }
                    self.block(part(-18., 13.7, 23.7), [3.95, 1.94, 1.2], WHITE);
                    self.block(part(-13.95, 13.7, 24.), [0.3, 1.85, 0.7], BLACK);
                }
                10 => {
                    self.block(part(-15.9, 15., 16.2), [3.45, 0.41, 2.93], RUBBER);
                    for n in 0..4 {
                        self.block(
                            part(-25. + 1.7 * n as f32, 9., 16.05),
                            [0.4, 2., 0.47],
                            BLACK,
                        );
                    }
                    self.block(part(34., 7.6, 3.9), [0.59, 2.65, 1.32], BLUE);
                }
                _ => {
                    self.block(part(-18., 16.34, 15.3), [4.4, 1.3, 3.95], BLUE);
                    self.block(part(-13.5, 16.34, 15.7), [0.38, 1.26, 3.2], BLACK);
                    self.block(part(29., 13.5, 5.5), [2.94, 2., 1.22], NAVY);
                }
            }
            if matches!(i, 1 | 2 | 5 | 7 | 8 | 11) {
                self.block(part(front, 3.77, 5.45), [0.33, 3.68, 1.61], BLACK);
                for n in 0..2 {
                    self.block(
                        part(front + 0.38, 3.77, 6.1 + 1.25 * n as f32),
                        [0.2, 3.52, 0.14],
                        GRAPHITE,
                    );
                }
            }
            if i == 6 || i == 0 || (sign < 0. && i != 9) {
                self.block(part(tail - 0.59, 6.96, 3.12), [1.16, 1.11, 1.9], SILVER);
                self.block(part(tail - 1.77, 6.96, 3.43), [0.16, 0.8, 1.34], BLACK);
            }
            if matches!(i, 1 | 2 | 3 | 5 | 6 | 7 | 9 | 11) {
                self.block(part(5., 14.68, 4.36), [6., 0.43, 0.63], base);
            }
        }
    }

    // Read the same lens across the grille/bonnet seam. On the sloping
    // part of the fender the glass turns up and away from the bumper.
    fn headlight(&self, x: f32, a: f32, z: f32) -> Option<Ink> {
        let [nose, width, ..] = *self.spec.hull.last().unwrap();
        let back = (nose as f32 - x).max(0.);
        if back > 8. || a < 0.6 {
            return None;
        }
        let id = self.id;
        // The wing drops away twice at its inner seam. Only the nose-facing
        // slope is glass. Keep the recessed bonnet edge painted.
        if (id == 4 && back > 1.3) || (id == 25 && back > 2.42) {
            return None;
        }
        // Fluted glass in a thin dark seal, with a chrome lower arc.
        // Radii include the bezel. Small driving lamps sit in the valance.
        let round = |y: f32, h: f32, radius: f32, rake: f32, glass: Ink| {
            let u = (a - y) / radius;
            let v = (z + back * rake - h) / radius;
            let r = u * u + v * v;
            if r > 1. || (back > 0.01 && rake == 0.) {
                return None;
            }
            Some(if r > 0.58 {
                BLACK
            } else if r > 0.42 {
                if v > 0. {
                    GRAPHITE
                } else {
                    SILVER
                }
            } else if v > 0.18 && u < 0.24 {
                0xfffffa
            } else if v < -0.31 {
                shade(glass, 191)
            } else if u.abs() < 0.17 {
                0xfff9df
            } else {
                glass
            })
        };
        let warm = 0xffce70;
        let cool = 0xbed9ef;
        let fog = match id {
            1 => round(9.49, 5.87, 1.08, 0., 0xffefa4),
            2 => round(9.21, 6.1, 1.52, 0., GOLD),
            8 => round(9.53, 5.55, 1.36, 0., GOLD),
            16 => round(10.47, 7.49, 1.64, 0., cool),
            19 => round(9.45, 5.84, 1.09, 0., cool),
            21 => round(8.67, 5.75, 1.05, 0., cool),
            _ => None,
        };
        if fog.is_some() {
            return fog;
        }
        let (rake, stations): (f32, &[[f32; 3]]) = match id {
            0 => {
                return round(2.28, 8.9, 1.79, 0.82, warm)
                    .or_else(|| round(6.56, 8.9, 1.79, 0.82, warm))
            }
            3 => {
                return round(9.36, 12.86, 2.43, 0.72, cool)
                    .or_else(|| round(4.61, 9.87, 1.74, 0.8, cool))
            }
            4 => return round(9.72, 12.63, 2.57, 0.36, 0xffdf9a),
            5 => {
                return round(5.96, 10.06, 1.68, 0.93, warm)
                    .or_else(|| round(10.21, 10.06, 2.04, 0.93, 0xffe6ac))
            }
            6 => {
                return round(5.54, 8.71, 1.77, 0.88, warm)
                    .or_else(|| round(9.96, 9.24, 2.04, 0.88, warm))
            }
            9 => {
                return round(6.31, 9.98, 1.68, 0.75, warm)
                    .or_else(|| round(10.72, 10.1, 1.97, 0.75, 0xffe6ac))
            }
            10 => {
                return round(9.26, 12.28, 2.52, 0.69, cool)
                    .or_else(|| round(4.67, 5.32, 1.19, 0., warm))
            }
            24 => {
                return round(6.61, 10.64, 1.93, 0.68, cool)
                    .or_else(|| round(10.78, 10.64, 1.93, 0.68, cool))
            }
            25 => return round(9.72, 12.91, 2.43, 0.51, cool),
            18 => (
                0.32,
                &[
                    [4.4, 10., 11.1],
                    [6., 8.7, 11.33],
                    [10.6, 8.65, 12.4],
                    [13., 9.1, 12.9],
                    [14.35, 11.05, 12.92],
                ],
            ),
            19 => (
                0.43,
                &[
                    [4.5, 8.9, 10.3],
                    [6.1, 8., 11.36],
                    [10., 8.34, 12.5],
                    [11.7, 8.8, 13.],
                    [12.8, 10.2, 13.5],
                    [14., 12.2, 13.7],
                ],
            ),
            20 => (
                0.54,
                &[
                    [5.4, 9.1, 10.5],
                    [7., 8.7, 11.6],
                    [11.6, 9.6, 13.1],
                    [13.58, 11., 13.9],
                    [15., 13.3, 14.],
                ],
            ),
            21 => (
                0.65,
                &[
                    [5.7, 8.26, 9.28],
                    [7.3, 7.88, 10.7],
                    [10., 8.02, 12.72],
                    [11.6, 8.7, 13.1],
                    [13.6, 10.9, 12.5],
                ],
            ),
            22 => (
                0.72,
                &[
                    [5., 8.1, 9.3],
                    [7.5, 8.38, 10.64],
                    [10.36, 8.85, 12.58],
                    [12.6, 10.35, 13.38],
                    [14.35, 13., 13.82],
                ],
            ),
            23 => (
                0.37,
                &[
                    [5.04, 9.3, 11.83],
                    [6.28, 8.81, 12.09],
                    [11.56, 8.87, 12.44],
                    [13.19, 9.5, 12.76],
                    [14., 10.6, 12.64],
                ],
            ),
            // Evo VI: shallow knife-edge and a long corner indicator.
            1 => (
                0.32,
                &[
                    [4.2, 9.55, 10.92],
                    [5.3, 8.48, 11.43],
                    [10.7, 8.43, 12.07],
                    [12.33, 8.7, 12.28],
                    [14.18, 9.38, 11.85],
                ],
            ),
            // GC8: taller, rounded reflector and separate wraparound corner.
            2 => (
                0.42,
                &[
                    [4.27, 8.63, 10.21],
                    [5.42, 7.88, 11.14],
                    [9.85, 7.94, 11.86],
                    [11.08, 8.19, 11.77],
                    [13.07, 8.69, 11.93],
                    [14.47, 9.2, 11.18],
                ],
            ),
            7 => (
                0.14,
                &[[6.43, 7.82, 12.1], [12.43, 7.82, 12.1], [13.93, 7.95, 12.]],
            ),
            8 => (
                0.31,
                &[
                    [5.13, 8.08, 11.65],
                    [6.28, 7.61, 11.9],
                    [11., 7.7, 12.43],
                    [12.46, 7.95, 12.37],
                    [13.72, 8.56, 12.08],
                ],
            ),
            11 => (
                0.15,
                &[
                    [6.93, 8.34, 12.42],
                    [11.97, 8.34, 12.42],
                    [12.6, 8.63, 12.18],
                ],
            ),
            // Yaris: an upswept hook terminating well back on the arch.
            12 => (
                0.48,
                &[
                    [5.12, 9.5, 10.33],
                    [7., 8.74, 11.91],
                    [10.46, 8.95, 13.28],
                    [12.86, 9.74, 13.85],
                    [14.26, 11.05, 14.24],
                    [15.46, 13.8, 14.64],
                ],
            ),
            // i20: triangular lamps slot into the upper grille.
            13 => (
                0.52,
                &[
                    [5.61, 10.21, 10.6],
                    [8.86, 8.06, 11.41],
                    [11.82, 9.28, 12.39],
                    [13.18, 10., 12.98],
                    [15.47, 12.53, 13.46],
                ],
            ),
            // Puma: rounded high pods on top of the fenders.
            14 => (
                0.76,
                &[
                    [7.86, 12.51, 13.39],
                    [8.56, 10.99, 15.13],
                    [10., 10.62, 16.09],
                    [11.75, 10.88, 16.61],
                    [13.22, 11.68, 16.24],
                    [14.23, 13.33, 15.44],
                    [14.49, 14.3, 14.65],
                ],
            ),
            // Fabia: faceted trapezoid, stepped lower edge.
            15 => (
                0.41,
                &[
                    [6.16, 10.12, 11.36],
                    [7.1, 8.94, 11.67],
                    [10.43, 9.05, 12.37],
                    [12.05, 9.93, 12.64],
                    [13.63, 10.1, 13.17],
                    [14.48, 12.5, 13.37],
                ],
            ),
            // C3: slim parallel light strips over separate low projectors.
            16 => (
                0.6,
                &[
                    [5., 10.78, 12.45],
                    [10.44, 10.82, 12.62],
                    [12.52, 10.97, 13.21],
                    [13.94, 11.85, 13.97],
                    [14.55, 13.48, 14.13],
                ],
            ),
            // Polo: horizontal top edge and dog-leg at the wing.
            17 => (
                0.32,
                &[
                    [4.34, 9.24, 11.73],
                    [5.48, 8.54, 11.76],
                    [10.7, 8.46, 12.18],
                    [11.9, 9.12, 12.26],
                    [13.03, 9.23, 12.36],
                    [14., 10., 12.32],
                ],
            ),

            _ => unreachable!(),
        };
        // Fit each outline inside the actual nose, leaving a painted lip.
        // Preserve the model-specific projector and indicator coordinates.
        let inner = stations[0][0];
        let outer = stations.last().unwrap()[0];
        let end = (width as f32 - 0.54).min(outer - 0.38);
        let start = (inner + 0.35).min(end - 5.8);
        if a < start || a > end {
            return None;
        }
        let u = inner + (a - start) * (outer - inner) / (end - start);
        let v = z + back * (1.09 - rake * 0.64);
        for pair in stations.windows(2) {
            let [[l, b, t], [r, h, k]] = [pair[0], pair[1]];
            if u > r {
                continue;
            }
            let f = (u - l) / (r - l);
            let lo = b + f * (h - b);
            let hi = t + f * (k - t);
            let mid = (lo + hi) * 0.5;
            let offset = match id {
                14 => 0.63,
                16 => 0.17,
                7 | 11 => -0.18,
                _ => 0.,
            };
            let lens = mid + (v - mid - offset) / if id == 16 { 0.91 } else { 0.86 };
            if lens < lo || lens > hi {
                return None;
            }
            return Some(self.reflector([u, lens - lo, hi - lens], inner, outer));
        }
        None
    }

    fn reflector(&self, [a, low, high]: P, inner: f32, outer: f32) -> Ink {
        let edge = (a - inner).min(outer - a);
        let rim = low.min(high).min(edge);
        let i = self.id;
        let ice = 0xeaffff;
        if rim < if i == 16 { 0.26 } else { 0.39 } {
            return BLACK;
        }
        if i == 16 {
            return if high < 0.92 { ice } else { SKY };
        }
        if i >= 18 {
            let core = (a - 9.83).hypot(low - 1.86);
            if a > 11.72 && matches!(i, 18 | 19) {
                return 0xff992c;
            }
            if core < 1.18 || (a - 7.16).hypot(low - 1.56) < 0.75 {
                return 0xfff9e3;
            }
            if core < 1.5 || high < 1.14 {
                return SILVER;
            }
            return if low < 1.07 { 0x818ba1 } else { GRAPHITE };
        }
        if i < 12 {
            let (corner, divider, tint) = match i {
                1 => (11.58, 8.33, 0xffedc4),
                2 => (11.13, 7.28, 0xffd25b),
                7 => (12.32, 9.41, 0xffefc6),
                8 => (11.1, 8.61, 0xffdd85),
                _ => (13., 14., 0xfff0cc),
            };
            if a > corner {
                return if a < corner + 0.38 {
                    BLACK
                } else if i == 2 || i == 8 {
                    SILVER
                } else if low < 1.6 {
                    0xed7015
                } else {
                    GOLD
                };
            }
            if (a - divider).abs() < 0.22 {
                return GRAPHITE;
            }
            if high < 0.87 {
                return if i == 7 { SKY } else { 0x75889d };
            }
            if low < 0.84 {
                return if i == 2 { GOLD } else { 0xce955c };
            }
            if i == 11 && (a - 9.53).hypot(low - 2.06) > 1.57 {
                return GRAPHITE;
            }
            if i == 7 && (a * 5.).sin() > 0.6 {
                return SILVER;
            }
            return if high < 1.76 || (a - divider - 1.38).abs() < 0.62 {
                0xfffff2
            } else {
                tint
            };
        }
        let (center, h) = match i {
            12 => (10.46, 2.38),
            13 => (9.34, 2.04),
            14 => (11.1, 3.04),
            15 => (10.7, 1.93),
            _ => (9.35, 2.06),
        };
        let rad = (a - center).hypot(low - h);
        let led = match i {
            12 => {
                (low < 1.42 && a > 7.1)
                    || (a > 12.14 && a < 13.26 && low < 2.66)
                    || (a >= 13. && high < 1.23)
            }
            13 => high < 1.22 || (low < 1.17 && a < 9.36),
            14 => {
                (rim < 1.33 && (a < 10.35 || low < 2.34 || a > 12.4)) || (high < 1.44 && a < 10.75)
            }
            15 => low < 1.18 || (a < 8.13 && high < 1.07),
            _ => low < 1.06 && a < 11.38 || (a - 7.58).abs() < 0.35 && low < 2.36,
        };
        if led {
            return ice;
        }
        if i == 17 && high < 1.02 {
            return RED;
        }
        if rad < 1.01 || (i == 12 || i == 17) && (a - 6.57).hypot(low - 1.68) < 0.6 {
            return 0xffffff;
        }
        if rad < 1.34 {
            return SKY;
        }
        if high < 1.12 || (i == 14 && high < 1.91) {
            return 0x526886;
        }
        if i == 15 && (a - 8.37).abs() < 0.63 {
            return SILVER;
        }
        if i == 14 && (a - 10.14).abs() < 0.46 && low < 2.52 {
            return ice;
        }
        0x192539
    }

    // Grille, intake, bumper paint and trim share the front panel's UVs.
    fn fascia(&self, a: f32, z: f32) -> Ink {
        let c = self.spec.base;
        let mesh = if (z * 5.4).cos() > 0.21 {
            0x303443
        } else {
            0x101220
        };
        let lip = if z < 4.6 { BLACK } else { shade(c, 203) };
        match self.id {
            24 => {
                if z > 8.3 {
                    if a < 3.35 && (a < 0.44 || a > 2.91 || z < 8.96 || z > 12.42) {
                        return SILVER;
                    }
                    return if a < 3.35 { BLACK } else { mesh };
                }
                if (7.94..8.33).contains(&z) {
                    return GRAPHITE;
                }
                if z > 6.9 && a > 9. && a < 12.5 {
                    return 0xff932d;
                }
                if z < 6.6 && (a < 6.8 || (a > 8.4 && a < 11.7)) {
                    return mesh;
                }
                WHITE
            }
            25 => {
                if z > 9.4 {
                    return RED;
                }
                if z > 8.8 {
                    return GOLD;
                }
                if a < 7.2 && z < 8.24 {
                    return mesh;
                }
                if a > 8.2 && z > 7.1 {
                    return SILVER;
                }
                BLUE
            }
            18 => {
                if z > 8.6 && a < 5.8 + (z - 10.) * 0.55 {
                    return mesh;
                }
                if z < 7.6 && (a < 6.25 || (a > 8.2 && a < 12.7)) {
                    return BLACK;
                }
                if (a - 7.2).hypot(z - 5.38) < 0.98 {
                    return RUBBER;
                }
                if z < 5. {
                    WHITE
                } else {
                    lip
                }
            }
            19 => {
                if (z > 8.4 && a < 5.1) || (z < 7.44 && a < 7.06) {
                    return mesh;
                }
                if a > 8.1 && z < 7.8 {
                    return BLACK;
                }
                lip
            }
            20 => {
                if (z > 9. && a < 5.6) || (z < 8.35 && a < 8.9 - 0.4 * (z - 5.)) {
                    return mesh;
                }
                if z < 7. && a > 10.15 {
                    return NAVY;
                }
                lip
            }
            21 => {
                if z > 8. && a < 6.5 {
                    return if (z - 9.41).abs() < 0.38 {
                        SILVER
                    } else {
                        BLACK
                    };
                }
                if z < 7.13 && a < 7.42 {
                    return mesh;
                }
                lip
            }
            22 => {
                if a < 7.2 + (z - 5.) * 0.82 && z < 8.64 {
                    mesh
                } else {
                    lip
                }
            }
            23 => {
                if z > 8.3 && a < 5.5 {
                    return if (a * 5.).cos() > 0.36 {
                        GRAPHITE
                    } else {
                        BLACK
                    };
                }
                if z < 7.5 && (a < 7.35 || a > 9.2) {
                    return mesh;
                }
                if z < 5.4 {
                    GREEN
                } else {
                    lip
                }
            }
            0 => {
                if z < 5.6 && a < 7. {
                    BLACK
                } else {
                    GREEN
                }
            }
            1 => {
                if z > 8.6 && a < 4.8 {
                    return mesh;
                }
                if z < 7.63 && a < 5.2 + 0.29 * (z - 4.) {
                    return mesh;
                }
                if z < 7.91 && a > 7.5 {
                    return RUBBER;
                }
                if z < 5.1 {
                    WHITE
                } else {
                    RED
                }
            }
            2 => {
                if z > 8.1 && a < 5.4 {
                    return mesh;
                }
                if z < 7.1 && a < 6.65 {
                    return mesh;
                }
                if z < 7.7 && a > 7.5 {
                    return NAVY;
                }
                c
            }
            3 | 10 => {
                if z < 6.8 && a < 6.4 {
                    mesh
                } else {
                    c
                }
            }
            4 => {
                if z > 9. {
                    RED
                } else if z > 8. {
                    GOLD
                } else if z < 5.8 && a < 4. {
                    GRAPHITE
                } else {
                    NAVY
                }
            }
            5 | 6 | 9 => {
                let width = match self.id {
                    5 => 3.51,
                    6 => 3.16,
                    _ => 4.02,
                };
                if z > 7.62 {
                    if a < 0.39 || (a - width).abs() < 0.29 {
                        return SILVER;
                    }
                    return if a < width { mesh } else { BLACK };
                }
                if z < 6.61 && a < 6.2 {
                    return mesh;
                }
                if self.id == 5 && z > 6.36 {
                    BLACK
                } else if a > 9. && z < 6.21 {
                    GOLD
                } else {
                    WHITE
                }
            }
            7 => {
                if z > 7.31 {
                    return mesh;
                }
                if z < 5.84 && a < 8. {
                    BLACK
                } else if z < 5.73 {
                    GOLD
                } else {
                    WHITE
                }
            }
            8 => {
                if z > 7.86 {
                    mesh
                } else if z < 6.82 {
                    BLACK
                } else {
                    WHITE
                }
            }
            11 => {
                if z > 8.22 && a < 7. {
                    BLACK
                } else if z < 7.3 && a < 6.48 {
                    mesh
                } else {
                    c
                }
            }
            // Large tapering GR opening with blade-shaped corner intakes.
            12 => {
                if z > 9.52 {
                    return BLACK;
                }
                if a < 10.61 - 0.79 * (z - 4.) {
                    return if a > 5.28 && z > 7.2 && z < 8.46 {
                        RED
                    } else {
                        mesh
                    };
                }
                if a > 11.1 - 0.16 * (z - 4.) {
                    return BLACK;
                }
                if z < 5.23 {
                    RED
                } else {
                    c
                }
            }
            // Wide inverted Hyundai hexagon, orange chin.
            13 => {
                if z < 4.98 {
                    return 0xff4a21;
                }
                if a < 10.18 - 0.83 * (8.66 - z).max(0.) {
                    return mesh;
                }
                if a > 10.23 && z < 7.37 {
                    NAVY
                } else {
                    c
                }
            }
            14 => {
                let border = 8.36 - (z - 8.67).abs() * 0.61 - a;
                if z > 5.26 && z < 11.63 && border > 0. {
                    return if border < 0.47 { 0x3976be } else { mesh };
                }
                if z < 5.12 || a > 9.4 && z < 8. {
                    BLACK
                } else {
                    c
                }
            }
            15 => {
                let border = 6.83 - (z - 10.23).abs() * 0.49 - a;
                if z > 7.61 && border > 0. {
                    return if border < 0.45 || z < 8.21 || z > 10.88 {
                        GRAPHITE
                    } else if (a * 5.).cos() > 0.1 {
                        0x465063
                    } else {
                        BLACK
                    };
                }
                if z < 6.45 && a < 9.43 || a > 9.5 && z < 7.74 {
                    BLACK
                } else {
                    lip
                }
            }
            16 => {
                if z > 10.52 {
                    return if (z - 11.6).abs() < 0.41 {
                        SILVER
                    } else {
                        BLACK
                    };
                }
                if a < 8.16 && z < 9.46 && (a - 6.46).max(0.).hypot(z - 7.) < 2.66 {
                    mesh
                } else if (a - 10.61).hypot(z - 7.55) < 2.78 {
                    BLACK
                } else {
                    c
                }
            }
            17 => {
                if z > 8.51 {
                    return if (z - 10.92).abs() < 0.39 { RED } else { BLACK };
                }
                if z < 7.25 && a < 9.25 || z < 7.26 && a > 10.37 {
                    mesh
                } else {
                    c
                }
            }
            _ => unreachable!(),
        }
    }

    // Sweep a closed aerofoil across the car. A pale leading edge and the
    // shadow under the trailing edge stay distinct even on a white boot lid.
    fn foil(&mut self, [x, span, z]: P, [chord, sweep, arch]: P, color: Ink) {
        let edge = blend(color, WHITE, if color == BLACK { 0.24 } else { 0.37 });
        let dark = blend(color, BLACK, 0.5);
        let section = |u: f32| {
            let v = u.abs().powi(4);
            let x = x + sweep * v;
            let z = z - arch * v;
            let l = chord * (1. - 0.2 * v);
            let point = |dx: f32, dz: f32| [x + dx * l, span * u, z + dz];
            [
                point(1., -0.36),
                point(0.66, 0.24),
                point(-0.74, 0.86),
                point(-1., 0.89),
                point(-1., -0.21),
                point(0.74, -0.98),
            ]
        };
        let mut a = section(-1.);
        for n in 1..=16 {
            let b = section(n as f32 / 8. - 1.);
            let top = match (self.id, n) {
                // Continue the works stripes over the 205 and S4 roof blades.
                (8, 3) => BLUE,
                (8, 4) => RED,
                (8, 5) => GOLD,
                (9, 3 | 14) => SKY,
                (9, 4 | 13) => RED,
                _ => color,
            };
            for (j, ink) in [edge, top, edge, dark, BLACK, dark].into_iter().enumerate() {
                let k = (j + 1) % 6;
                self.panel([a[j], a[k], b[k], b[j]], Paint::Flat(ink));
            }
            a = b;
        }
        for u in [-1., 1.] {
            let [a, b, c, d, e, f] = section(u);
            self.panel([a, b, c, f], Paint::Flat(dark));
            self.panel([c, d, e, f], Paint::Flat(dark));
        }
    }

    // Raked end plates. Each pair of sections gives the fore/aft position,
    // half chord and height of the foot and the tip respectively.
    fn fins(&mut self, span: f32, foot: P, tip: P, color: Ink) {
        for s in [-1., 1.] {
            let section = |[x, w, z]: P| {
                let y = s * span;
                [
                    [x - w, y - 0.65, z],
                    [x + w, y - 0.65, z],
                    [x + w, y + 0.65, z],
                    [x - w, y + 0.65, z],
                ]
            };
            let a = section(foot);
            let b = section(tip);
            for (j, k) in [188, 230, 218, 141].into_iter().enumerate() {
                let l = (j + 1) % 4;
                self.panel([a[j], b[j], b[l], a[l]], Paint::Flat(shade(color, k)));
            }
            self.panel(b, Paint::Flat(blend(color, WHITE, 0.18)));
        }
    }
    fn spoiler(&mut self) {
        // The hull wraps toward the bumpers, but freestanding blades and
        // their supports have their own curvature.
        self.coachwork = false;
        match self.id {
            0 => {
                self.fins(12.8, [-30., 3., 13.], [-32., 1.15, 16.3], WHITE);
                self.foil([-32., 13.6, 16.], [1.45, 0.6, 0.3], WHITE);
                self.foil([-12.9, 10.6, 20.45], [1., 0.8, 0.55], BLACK);
            }
            1 => {
                self.fins(12.25, [-32.5, 3.8, 15.], [-35., 2.05, 23.5], RED);
                self.foil([-34., 12.4, 19.1], [1.32, 0.35, 0.], RUBBER);
                self.foil([-35., 12.9, 22.72], [2.16, 0.45, 0.1], RED);
            }
            2 => {
                self.fins(12.36, [-31.1, 3.5, 14.4], [-33.5, 2.38, 21.46], BLUE);
                self.fins(5.1, [-32., 1.62, 14.9], [-33.3, 1.14, 20.25], NAVY);
                self.foil([-33.5, 13.4, 20.65], [2.36, 0.57, 0.12], BLUE);
            }
            3 => {
                self.fins(11.9, [-31., 3.82, 13.], [-34.34, 2.27, 20.12], WHITE);
                self.foil([-34.56, 12.76, 20.82], [2.55, 0.85, 1.2], WHITE);
            }
            4 => {
                // A low rubber-edged tray cupping the louvred engine cover.
                for side in [-1., 1.] {
                    let mut a = [[-26., 0., 14.6], [-34.8, 0., 15.42], [-34.8, 0., 13.2]];
                    for n in 1..=10 {
                        let t = n as f32 / 10.;
                        let y = side * 12.52 * t;
                        let curve = t.powi(4);
                        let b = [
                            [-26.25 - 1.6 * curve, y, 14.6 + curve],
                            [-34.8 + 1.68 * curve, y, 15.42 + curve],
                            [-34.8 + 1.68 * curve, y, 13.2],
                        ];
                        self.panel(
                            [a[0], a[1], b[1], b[0]],
                            Paint::Flat(if n <= 7 { RUBBER } else { WHITE }),
                        );
                        self.panel([a[1], a[2], b[2], b[1]], Paint::Flat(shade(WHITE, 184)));
                        a = b;
                    }
                    self.panel([a[0], a[1], a[2], a[0]], Paint::Flat(GRAPHITE));
                }
                for n in 0..4 {
                    self.block(
                        [-27.3 - 1.54 * n as f32, 0., 14.8 + n as f32 * 0.16],
                        [0.36, 8.85, 0.43],
                        0x616475,
                    );
                }
                self.foil([-34.54, 12.82, 15.72], [1.14, 1.65, -0.8], BLACK);
            }
            5 => {
                self.fins(10.55, [-22.7, 1.9, 21.1], [-25.9, 1.1, 23.9], WHITE);
                self.foil([-25.6, 11.92, 23.54], [2.2, 0.64, 0.25], WHITE);
                self.block([-27.6, 0., 23.12], [0.36, 11.6, 0.7], NAVY);
                self.block([-33.85, 0., 3.36], [1.48, 15.86, 2.65], WHITE);
                self.block([-35.18, 0., 5.4], [0.4, 15.65, 1.1], RUBBER);
            }
            6 => {
                // The 037's upswept tail grows from the clamshell.
                self.fins(14.55, [-30., 6.1, 13.2], [-36.1, 1.3, 19.64], WHITE);
                for s in [-1., 1.] {
                    let row = |x, z, w: f32| [[x, 0., z], [x, s * w, z]];
                    let mut a = row(-25., 14.3, 14.);
                    for (x, z, w, col) in [
                        (-31., 15.7, 14.6, WHITE),
                        (-35.86, 19.3, 15., WHITE),
                        (-36.1, 14., 15., 0xa2a0a5),
                    ] {
                        let b = row(x, z, w);
                        self.panel([a[0], a[1], b[1], b[0]], Paint::Flat(col));
                        a = b;
                    }
                }
                for (y, width, ink) in [(0., 1.4, RED), (-2.2, 0.82, NAVY), (2.2, 0.82, NAVY)] {
                    self.panel(
                        [
                            [-31., y - width, 15.77],
                            [-31., y + width, 15.77],
                            [-35.86, y + width, 19.37],
                            [-35.86, y - width, 19.37],
                        ],
                        Paint::Flat(ink),
                    );
                }
                self.foil([-36.14, 15.4, 19.32], [1.25, 0.3, 0.1], WHITE);
            }
            7 => {
                self.fins(15.64, [-31.4, 5.08, 14.8], [-33.64, 3.8, 25.06], GOLD);
                self.foil([-33.95, 16., 19.46], [2.52, 0., 0.], RUBBER);
                self.foil([-34.1, 16., 23.95], [3.58, 0., 0.], GOLD);
            }
            8 => {
                self.fins(12.56, [-27.9, 3.6, 17.], [-30.54, 2.74, 28.17], WHITE);
                self.foil([-30.78, 14.24, 27.56], [2.97, 0.47, 0.13], RUBBER);
            }
            9 => {
                self.fins(12.1, [-26.4, 4.3, 19.], [-29.8, 2.7, 28.5], WHITE);
                self.foil([-29., 14.55, 27.9], [3.65, 0.36, 0.21], WHITE);
                self.block([-32.1, 0., 25.32], [0.65, 14.4, 3.2], WHITE);
                self.block([-34., 0., 8.4], [0.55, 16., 0.96], NAVY);
                // Open lower valance, transaxle, triangulated rear links and twin pipes.
                self.block([-34.55, 0., 2.4], [0.82, 2.2, 3.8], GRAPHITE);
                for s in [-1., 1.] {
                    self.panel(
                        [
                            [-35., s * 1.6, 3.],
                            [-35., s * 11.7, 7.],
                            [-35., s * 11.7, 7.88],
                            [-35., s * 1.6, 3.82],
                        ],
                        Paint::Flat(0x9ca4ae),
                    );
                    self.block([-34.54, s * 7., 2.8], [0.44, 5.75, 0.65], GRAPHITE);
                    self.block([-34.8, s * 7.9, 4.6], [1.8, 1.38, 2.1], SILVER);
                    self.block([-36.7, s * 7.9, 4.95], [0.2, 0.99, 1.43], BLACK);
                }
            }
            10 => {
                self.fins(12.72, [-26.8, 5.89, 13.67], [-31.57, 2.42, 18.43], WHITE);
                self.foil([-32.36, 13.64, 19.96], [2.54, 1.2, 2.18], WHITE);
            }
            11 => {
                self.fins(14.38, [-24.92, 4.17, 15.27], [-28.65, 3.5, 28.58], BLUE);
                self.foil([-28.97, 15.48, 27.56], [3.22, 0.39, 0.4], BLUE);
            }
            _ => unreachable!(),
        }
        self.coachwork = true;
    }
    fn legend_paint(&self, x: f32, y: f32, z: f32, side: bool) -> Ink {
        if self.id == 24 {
            if side {
                if (x + 5.85).abs() < 0.20 && z > 4.8 {
                    return shade(WHITE, 145);
                }
                if (x + 4.).abs() < 1.47 && (z - 13.25).abs() < 0.48 {
                    return BLACK;
                }
                if (z - 12.).abs() < 0.22 {
                    return SILVER;
                }
                if x.abs() > 30. && (z - 7.5).abs() < 0.53 {
                    return GRAPHITE;
                }
            } else if (16.1..18.2).contains(&x) && y.abs() < 9.4 {
                return if (y * 3.5).cos() > 0. {
                    BLACK
                } else {
                    GRAPHITE
                };
            }
            let stripe = if side {
                -x + (10. - z) * 1.12
            } else {
                y + (x - 25.) * 0.33 + 11.6
            };
            return if !side && x < 13. {
                WHITE
            } else if (8.0..10.6).contains(&stripe) {
                0x00aef0
            } else if (10.6..13.4).contains(&stripe) {
                BLUE
            } else if (13.4..16.6).contains(&stripe) {
                RED
            } else {
                WHITE
            };
        }
        if side && x < -8. && x > -13.6 && (7.2..12.7).contains(&z) {
            return if (z * 2.7).cos() > 0.65 { BLUE } else { RUBBER };
        }
        if !side && x < -23. && y.abs() < 9. && (x * 3.).cos() > 0. {
            return GRAPHITE;
        }
        if !side && x > 17. && x < 20. && y.abs() < 4.9 {
            return BLACK;
        }
        let belt = z - ((x.abs() - self.spec.axle) / 9.).cos() * 1.4;
        if !side || belt > 12.1 {
            WHITE
        } else if belt > 11.16 {
            RED
        } else if belt > 10.35 {
            GOLD
        } else {
            BLUE
        }
    }
    fn trim(&mut self) {
        if self.id >= 24 {
            self.coachwork = false;
            if self.id == 24 {
                self.fins(12.1, [-32., 2.8, 14.4], [-34., 1.4, 19.5], WHITE);
                for sign in [-1., 1.] {
                    self.block([-28.6, sign * 13.8, 1.34], [0.46, 2.1, 4.6], RUBBER);
                    self.block([0., sign * 14.36, 3.8], [14.5, 0.64, 1.53], WHITE);
                }
                self.foil([-34., 13., 19.5], [1.68, 0.39, 0.12], WHITE);
                self.block([36.6, 0., 4.18], [1.12, 14.4, 0.56], WHITE);
            } else {
                self.fins(13.45, [-28.8, 6.85, 15.2], [-33., 2.68, 20.8], WHITE);
                self.foil([-33., 14., 20.6], [2.65, 0.98, 0.45], WHITE);
                self.block([-9.54, 0., 24.7], [2.78, 4.35, 1.94], WHITE);
                self.block([-6.78, 0., 25.21], [0.2, 3.8, 1.15], BLACK);
                self.block([35.3, 0., 5.46], [1.5, 10., 0.48], SILVER);
            }
            self.coachwork = true;
            return;
        }
        if self.id >= 18 {
            self.period_trim();
            return;
        }
        if self.id >= 12 {
            self.modern_trim();
            return;
        }
        let i = self.id;
        let d = self.spec;
        let c = d.base;
        self.spoiler();
        for s in [-1., 1.] {
            match i {
                0 => {}
                1 => {
                    self.block([23., s * 4., 13.5], [3.1, 2.5, 1.], BLACK);
                    self.block([3., s * 3., 24.6], [2.3, 2., 1.7], RED);
                    self.block([5.4, s * 3., 25.], [0.25, 1.5, 1.], BLACK);
                }
                2 => {
                    self.block([24., s * 7., 13.5], [2., 1.3, 1.], NAVY);
                }
                3 => {
                    self.block([25., s * 7.5, 12.], [2., 1., 1.], RUBBER);
                }
                4 => {
                    // Recessed bumper indicators below the two fenders.
                    self.block([36., s * 6.2, 5.4], [0.2, 1.42, 0.82], 0xffefa4);
                    self.block([34.45, s * 10.24, 5.83], [0.39, 1.26, 0.78], GOLD);
                }
                6 | 9 => {
                    let front = if i == 6 { 37.45 } else { 35.45 };
                    self.block([front - 1., s * 10., 4.1], [1.8, 4.7, 1.3], WHITE);
                    if i == 9 {
                        self.block([-17., s * 13.4, 15.], [5., 2.3, 9.], WHITE);
                        self.block([-11.8, s * 13.5, 16.], [0.4, 2., 7.3], BLACK);
                        self.block([-17., s * 15.8, 16.], [3.6, 0.2, 6.], NAVY);
                    }
                }
                7 => {
                    self.block([34., s * 14.5, 3.], [4.4, 2.1, 4.], GOLD);
                    for n in 0..4 {
                        self.block(
                            [-23. + n as f32 * 2., s * 15., 16.8],
                            [0.55, 1.6, 0.6],
                            RUBBER,
                        );
                    }
                }
                8 => {
                    self.block([-17., s * 14., 13.], [5.3, 2., 7.4], WHITE);
                    self.block([-11.5, s * 14., 15.], [0.5, 1.7, 5.1], BLACK);
                }
                10 => {
                    self.block([-16., s * 13., 14.], [4.5, 1.9, 5.5], BLUE);
                    self.block([-11.4, s * 13., 14.], [0.2, 1.7, 4.9], RUBBER);
                }
                11 => {
                    self.block([30., s * 12.7, 4.], [3., 3.9, 2.4], BLUE);
                    self.block([-16., s * 15., 12.], [4., 2., 8.], NAVY);
                    self.block([-11.7, s * 15., 13.], [0.35, 1.85, 6.], BLACK);
                }
                _ => {
                    self.block([22., s * 5.3, 14.], [3., 1.4, 0.5], GRAPHITE);
                }
            }
        }
        if i >= 6 {
            if i == 10 || i == 9 || i == 11 {
                let top = if i == 10 { 24. } else { 26. };
                self.block(
                    [-9., 0., top - 0.7],
                    [3.6, 6., 2.],
                    if i == 11 { BLUE } else { WHITE },
                );
                self.block([-5.3, 0., top], [0.32, 5., 1.2], BLACK);
            }
            if i == 7 || i == 11 {
                let lip = if i == 7 { 37. } else { 32. };
                self.block(
                    [lip, 0., 2.3],
                    [2.5, 17., 1.4],
                    if i == 7 { GOLD } else { NAVY },
                );
            }
        }
        for sign in [-1., 1.] {
            self.block(
                [-d.axle - d.radius - 0.9, sign * 13.8, 1.],
                [0.52, 2.1, 5.],
                if matches!(i, 1 | 2 | 5) { RED } else { RUBBER },
            );
        }
        if i == 0 || i == 2 {
            let h = if i == 2 { 24. } else { 21. };
            self.block([0., 0., h - 0.4], [2.5, 4., 1.8], c);
            self.block([2.6, 0., h], [0.3, 3., 1.2], BLACK);
        }
        if i == 2 || i == 3 {
            let h = if i == 2 { 14. } else { 12.7 };
            self.block([22., 0., h - 1.], [3., 4.4, 2.3], c);
            self.block([25.1, 0., h - 0.4], [0.3, 3.8, 1.6], BLACK);
        }
    }
    // The paint is sampled in panel space, so the diagonals stay registered
    // across the door, fender and bonnet through the full turn.
    fn period_paint(&self, x: f32, y: f32, z: f32, side: bool) -> Ink {
        let a = y.abs();
        let slash = if side {
            z - 9. + x * 0.38
        } else {
            a - 6. - (x - 23.) * 0.31
        };
        match self.id {
            18 => {
                if z > 20. {
                    return RED;
                }
                if side && slash < -1. && slash > -5. {
                    GRAPHITE
                } else if slash.abs() < 1.62 || (side && z < 5.7) {
                    WHITE
                } else {
                    RED
                }
            }
            19 => {
                let crescent = z - 7. + x * 0.32 + 0.015 * x * x;
                if side && (crescent.abs() < 1.25 || (x < 0. && (crescent - 4.).abs() < 2.)) {
                    YELLOW
                } else if !side && x > 20. && (a - 11.).abs() < 0.7 {
                    GOLD
                } else {
                    0x1647ce
                }
            }
            20 => {
                if z > 21. {
                    WHITE
                } else if slash.abs() < 1.8 {
                    GREEN
                } else if (slash + 5.).abs() < 2.2 || (side && z < 6.) {
                    NAVY
                } else {
                    WHITE
                }
            }
            21 => {
                if z > 21. || x < -13. {
                    BLUE
                } else if side && (z - 13. + x * 0.16).abs() < 0.88 {
                    GOLD
                } else {
                    RED
                }
            }
            22 => {
                if z > 21. {
                    SILVER
                } else if side && z < 6.4 {
                    BLACK
                } else if (side && (slash - 1.8).abs() < 2.8)
                    || (!side && (y + x * 0.53 - 12.).abs() < 2.65)
                {
                    RED
                } else {
                    SILVER
                }
            }
            _ => {
                if side && (slash + 5.).abs() < 2.2 {
                    BLACK
                } else if (side && slash.abs() < 3.6) || (!side && a > 4. && a < 11.5) {
                    0x179747
                } else {
                    WHITE
                }
            }
        }
    }
    fn period_trim(&mut self) {
        let i = self.id;
        let n = i - 18;
        let nose = self.spec.hull.last().unwrap()[0] as f32;
        let roof = self.spec.glass[2][4] as f32;
        let (x, z, w, chord, foot, color) = [
            (-35.6, 22.8, 13., 1.86, 15., RED),
            (-34.9, 23.7, 13.4, 2.09, 14.5, BLUE),
            (-29.5, 26.3, 14.38, 2.91, 20., NAVY),
            (-30.6, 23.9, 13.77, 2.74, 17.9, BLACK),
            (-34.6, 21.1, 13.28, 2.38, 15., BLACK),
            (-29.3, 26.1, 13.7, 2.37, 21., RUBBER),
        ][n];
        self.coachwork = false;
        self.fins(w - 1., [x + 2.65, 3.6, foot], [x, 1.9, z + 0.28], color);
        self.foil([x, w, z], [chord, 0.71, 0.19], color);
        if i == 19 {
            self.foil([x + 1., w - 1., 18.47], [1.34, 0.51, 0.], NAVY);
            self.fins(4.65, [x + 1.9, 1.5, 15.], [x, 1.2, z], BLUE);
            self.foil([-18., 11.78, 24.56], [1.3, 0.32, 0.32], BLUE);
            self.block([21.4, 0., 13.25], [3.7, 5.6, 2.4], BLUE);
            self.block([25.05, 0., 13.8], [0.36, 4.96, 1.37], BLACK);
        } else if i == 18 {
            self.block([23.3, 0., 14.28], [2.46, 5.39, 0.53], RUBBER);
            for x in [22., 23.4, 24.8] {
                self.block([x, 0., 14.81], [0.21, 5.19, 0.24], GRAPHITE);
            }
        }
        self.coachwork = true;
        self.block(
            [-4., 0., roof - 0.28],
            [3.2, 4.3, 1.92],
            [RED, BLUE, WHITE, BLUE, SILVER, GREEN][n],
        );
        self.block([-0.76, 0., roof + 0.16], [0.24, 3.71, 1.15], BLACK);
        self.block([nose - 1.16, 0., 2.75], [1.71, 14.45, 0.87], RUBBER);
        for s in [-1., 1.] {
            if i >= 20 {
                for k in 0..3 {
                    self.block(
                        [
                            19.5 + 1.42 * k as f32,
                            s * (6.25 + 0.39 * k as f32),
                            if i == 21 { 13.36 } else { 14.26 },
                        ],
                        [0.45, 1.96, 0.45],
                        RUBBER,
                    );
                }
            }
            if i == 20 {
                self.panel(
                    [
                        [-33., s * 14.3, 15.5],
                        [-25.1, s * 12.4, 24.2],
                        [-23.73, s * 12.65, 24.],
                        [-30.3, s * 15.28, 15.3],
                    ],
                    Paint::Flat(RED),
                );
            }
            self.block(
                [-self.spec.axle - 6.8, s * 13.8, 1.],
                [0.54, 2., 5.23],
                RUBBER,
            );
            self.block(
                [0., s * 14.93, 3.1],
                [12., 0.84, 1.16],
                if i == 19 { BLUE } else { BLACK },
            );
        }
    }
    fn modern_paint(&self, x: f32, y: f32, z: f32, side: bool) -> Ink {
        let a = y.abs();
        let k = if side {
            z - 9. - x * 0.32
        } else {
            a - 0.42 * (x - 13.)
        };
        match self.id {
            12 => {
                // White Yaris, asymmetric red slash and black quarters.
                if z > 22. {
                    if y + x * 0.42 > 1. {
                        RED
                    } else {
                        BLACK
                    }
                } else if (k + 2.).abs() < 2.4 || (side && x < -13. && z > 10.) {
                    RED
                } else if k < -3. || (side && x < -6.) || (!side && x > 14. && y < -8.) {
                    BLACK
                } else {
                    WHITE
                }
            }
            13 => {
                // Powder blue with triangular navy and orange panels.
                if z > 22. {
                    if a < 5. {
                        NAVY
                    } else {
                        0xff5726
                    }
                } else if (k - 2.).abs() < 1.25 || (side && z < 6.) || x < -22. {
                    0xff4a21
                } else if k > 2. || x < -6. {
                    NAVY
                } else {
                    self.spec.base
                }
            }
            14 => {
                // Neon diagonal strokes.
                if (k + x * 0.53).rem_euclid(11.) < 2.1 {
                    0xfb3489
                } else if k.abs() < 2. || x < -17. {
                    0x177dec
                } else if z > 22. {
                    NAVY
                } else {
                    self.spec.base
                }
            }
            15 => {
                if z > 21. || (side && z < 6.2) {
                    BLACK
                } else if (k - 4.).abs() < 1.6 {
                    WHITE
                } else if (k - 5.) > 0. || x < -14. {
                    0x075049
                } else {
                    self.spec.base
                }
            }
            16 => {
                if z > 22. {
                    WHITE
                } else if (k - 1.).abs() < 1.5 || (!side && x > 19. && a < 3.) {
                    WHITE
                } else if k > 6. || (side && z < 7.) {
                    RUBBER
                } else {
                    RED
                }
            }
            _ => {
                if (k + 1.).abs() < 0.95 {
                    RED
                } else if k > 2. && k < 6. {
                    0x0b9de5
                } else if k > 6. || x < -19. {
                    NAVY
                } else {
                    WHITE
                }
            }
        }
    }

    fn modern_trim(&mut self) {
        let n = self.id - 12;
        let nose = self.spec.hull.last().unwrap()[0] as f32;
        let top = self.spec.glass[2][4] as f32;
        let base = self.spec.base;
        let (x, w, z, chord, post) = [
            (-29.86, 15.2, 27.83, 3.35, 10.7),
            (-29.95, 15.55, 27.32, 3.12, 12.6),
            (-29.15, 15.1, 27.96, 3.64, 9.24),
            (-29., 13.4, 26.8, 2.24, 10.6),
            (-28.1, 13.8, 27.5, 2.53, 11.4),
            (-29.25, 13.44, 26.57, 2.33, 10.3),
        ][n];
        self.coachwork = false;
        self.fins(post, [x + 5.1, 3.5, 20.2], [x, 1.84, z + 0.12], RUBBER);
        if n < 3 {
            self.foil([x + 1.6, w - 1.6, z - 3.42], [2., 0.82, 0.12], BLACK);
            self.fins(
                w - 0.56,
                [x + 1.3, 2.8, z - 3.82],
                [x, 3.32, z + 0.67],
                base,
            );
        }
        self.foil(
            [x, w, z],
            [chord, 0.9, 0.45],
            [BLACK, NAVY, RUBBER, BLACK, RED, GRAPHITE][n],
        );
        self.coachwork = true;
        self.block(
            [-4., 0., top - 0.9],
            [3.62, 4.74, 2.4],
            [WHITE, 0xff5924, 0x346cc6, 0x128665, WHITE, BLUE][n],
        );
        self.block([-0.3, 0., top - 0.24], [0.44, 4.12, 1.42], BLACK);
        self.block([nose - 0.63, 0., 2.46], [2.5, 15.63, 1.14], BLACK);
        for sign in [-1., 1.] {
            // Wheel arch vents, side skirts, sill extensions and hood extractors.
            let (start, offset, width, slant, fins) = [
                (19.1, 5.2, 2.1, 0.48, 3),
                (18.2, 6.41, 1.58, -0.65, 4),
                (18.6, 6.86, 1.49, 0.73, 3),
                (19., 4.51, 2.85, 0.21, 2),
                (20., 6.32, 1.73, -0.22, 3),
                (18.74, 5.23, 1.67, 0.0, 2),
            ][n];
            for j in 0..fins {
                let x = start + j as f32 * 1.94;
                let k = self.spec.hull.partition_point(|p| (p[0] as f32) < x) - 1;
                let xs = self.spec.hull[k][0] as f32;
                let h = curve(
                    self.spec.hull,
                    k,
                    (x - xs) / (self.spec.hull[k + 1][0] as f32 - xs),
                )[2];
                self.block(
                    [x, sign * (offset + j as f32 * slant), h + 0.21],
                    [0.61, width, 0.37],
                    RUBBER,
                );
            }
            self.block([0., sign * 14.75, 3.13], [13.93, 1.31, 1.24], BLACK);
            self.block(
                [-self.spec.axle - 6.7, sign * 13.8, 1.],
                [0.6, 2., 5.],
                RUBBER,
            );
            if n < 3 {
                // Sloped scoops with dark recessed vanes, flush at the sill.
                let front = [-10.55, sign * 15.42, 7.23];
                let high = [-12.26, sign * 15.38, 14.74];
                let lip = [-15.15, sign * 17.82, 14.89];
                let heel = [-15.29, sign * 17.41, 7.53];
                self.panel([front, high, lip, heel], Paint::Flat(BLACK));
                self.panel(
                    [high, [-18., sign * 16., 15.4], lip, lip],
                    Paint::Flat(base),
                );
                self.panel(
                    [
                        heel,
                        lip,
                        [-18.7, sign * 16.68, 15.2],
                        [-17., sign * 16.63, 7.4],
                    ],
                    Paint::Flat(shade(base, 180)),
                );
                for k in 0..3 {
                    self.block(
                        [-13.5, sign * 16.68, 8.48 + 1.79 * k as f32],
                        [1.74, 0.63, 0.32],
                        GRAPHITE,
                    );
                }
                for k in 0..2 {
                    self.block(
                        [nose - 2.7, sign * 14.8, 5.2 + k as f32 * 1.96],
                        [2.47, 1.22, 0.52],
                        BLACK,
                    );
                }
            }
        }
    }

    fn wheels(&mut self, car: &Car, ground: f32) {
        let d = self.spec;
        let r = d.radius;
        for k in 0..4 {
            self.part = k as u8 + 1;
            let s = if k % 2 == 0 { -1. } else { 1. };
            let (sn, cs) = if k < 2 { car.steer.sin_cos() } else { (0., 1.) };
            let cx = if k < 2 { d.axle } else { -d.axle };
            let height = (car.ride.wheels[k].z - ground) * PX / 2. + r;
            let point = |u: f32, v: f32, offset: f32| {
                [
                    cx + u * cs - offset * sn,
                    s * 13.4 + u * sn + offset * cs,
                    height + v,
                ]
            };
            let edge = |n: usize, t: f32| {
                let (v, u) = (n as f32 * TAU / 20.).sin_cos();
                point(u * r, v * r, s * t)
            };
            for j in 0..20 {
                let col = match j {
                    1..=4 => GRAPHITE,
                    5..=8 => RUBBER,
                    _ => BLACK,
                };
                self.panel(
                    [
                        edge(j, 2.3),
                        edge(j + 1, 2.3),
                        edge(j + 1, -2.3),
                        edge(j, -2.3),
                    ],
                    Paint::Flat(col),
                );
            }
            let coords = [[-r, -r, 0.], [r, -r, 0.], [r, r, 0.], [-r, r, 0.]];
            let metal = if matches!(self.id, 0 | 2 | 19 | 24) {
                GOLD
            } else {
                WHITE
            };
            self.face(
                coords.map(|[u, v, _]| point(u, v, s * 2.35)),
                coords,
                Paint::Wheel(car.rotation[k] * TAU, metal),
            );
            self.face(
                coords.map(|[u, v, _]| point(u, v, -s * 2.35)),
                coords,
                Paint::Wheel(0., RUBBER),
            );
        }
    }

    fn render(&mut self, car: &Car, ground: f32) {
        let l = self.spec.hull.last().unwrap()[0] as f32;
        self.plane = [0., 0., 0.];
        for s in [-1., 1.] {
            self.panel(
                [
                    [-l, 0., 0.],
                    [l, 0., 0.],
                    [l - 4., s * 15., 0.],
                    [-l + 4., s * 15., 0.],
                ],
                Paint::Flat(SHADOW),
            );
        }
        for p in &mut self.pixels {
            p.0 = -1e5;
        }
        self.plane = [
            (car.ride.z - ground) * PX / 2.,
            car.ride.pitch,
            car.ride.roll,
        ];
        self.panels = car.damage.panels;
        self.coachwork = true;
        self.body();
        self.coachwork = false;
        self.panels = [0.; 4];
        self.plane = [0.; 3];
        self.wheels(car, ground);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_views() {
        for i in 0..CARS.len() {
            for turn in 0..72 {
                let mut car = Sprite::new(i, TAU * turn as f32 / 72., 0.57735);
                car.render(&Car::default(), 0.);
                let mut count = 0;
                for (j, p) in car.pixels.iter().enumerate() {
                    if p.1 > SHADOW {
                        assert!((1..N - 1).contains(&(j % N)) && (1..N - 1).contains(&(j / N)));
                        count += 1;
                    }
                }
                assert!(count > 900, "{i} at {turn} only {count} pixels");
            }
        }
    }
    #[test]
    fn airborne_shadow_and_wheel_travel() {
        let mut sprite = Sprite::new(4, 0., 0.18);
        let mut car = Car::default();
        for wheel in &mut car.ride.wheels {
            wheel.z = 1.;
        }
        car.ride.z = 1.1;
        car.ride.pitch = 0.1;
        sprite.render(&car, 0.);
        let shadow = sprite.pixels.iter().position(|v| v.1 == SHADOW).unwrap() / N;
        let wheel = sprite.pixels.iter().rposition(|v| v.1 > SHADOW).unwrap() / N;
        assert!(shadow > wheel);
        car.ride.wheels[1].z -= 0.2;
        let mut other = Sprite::new(4, 0., 0.18);
        other.render(&car, 0.);
        assert_ne!(other.pixels, sprite.pixels);
    }
}
pub fn export(name: &str, w: usize, h: usize, pixels: &[u8]) {
    let f =
        std::fs::File::create(crate::art().join("sprites").join(format!("{name}.png"))).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header()
        .unwrap()
        .write_image_data(pixels)
        .unwrap();
}
// Snap the twice-resolution illustration to its pixel grid, with a limited
// number of intermediate tones at the seams. The tire cutouts are transparent.
fn body_pixel(s: &Sprite, x: i32, y: i32, parked: bool) -> Ink {
    let base = ((MID as i32 + 2 * y) * N as i32 + MID as i32 + 2 * x) as usize;
    let mut n = 0;
    let mut rgb = [0u32; 3];
    let mut tire = false;
    for j in [base, base + 1, base + N, base + N + 1] {
        let c = s.pixels[j].1;
        if !parked && s.tags[j] != 0 {
            tire = true;
            continue;
        }
        if c <= SHADOW {
            continue;
        }
        n += 1;
        for (i, k) in [16, 8, 0].into_iter().enumerate() {
            rgb[i] += (c >> k) & 255;
        }
    }
    if n < 2 {
        if tire {
            return 0;
        }
        return if [base - 2, base + 2, base - 2 * N, base + 2 * N]
            .iter()
            .any(|&j| s.pixels[j].1 > SHADOW && (parked || s.tags[j] == 0))
        {
            BLACK
        } else {
            0
        };
    }
    let [r, g, b] = rgb.map(|v| ((v / n + 2) / 4 * 4).min(255));
    let col = (r << 16) | (g << 8) | b;
    if n == 2 {
        blend(BLACK, col, 0.68)
    } else {
        col
    }
}
// Average quiet 2x2 areas, preserving one-pixel trim, lamp contours,
// painted edges and the exact binary alpha at the silhouette and arches.
// All input frames have even dimensions and binary alpha.
fn race_pixels(sheet: &mut [u8], width: usize) {
    assert!(width > 0 && width % 2 == 0 && sheet.len() % (8 * width) == 0);
    for rows in sheet.chunks_exact_mut(8 * width) {
        let (top, bottom) = rows.split_at_mut(4 * width);
        for (a, b) in top.chunks_exact_mut(8).zip(bottom.chunks_exact_mut(8)) {
            let mut rgb = [0u16; 3];
            let mut coverage = 0;
            for pixel in a.chunks_exact(4).chain(b.chunks_exact(4)) {
                if pixel[3] != 0 {
                    coverage += 1;
                    for (sum, &c) in rgb.iter_mut().zip(pixel) {
                        *sum += u16::from(c);
                    }
                }
            }
            if coverage != 4 {
                continue;
            }
            if a.chunks_exact(4)
                .chain(b.chunks_exact(4))
                .any(|p| (0..3).any(|ch| (4 * u16::from(p[ch])).abs_diff(rgb[ch]) > 4 * 34))
            {
                continue;
            }
            let ink = {
                let [r, g, b] = rgb.map(|sum| ((sum + coverage / 2) / coverage) as u8);
                [r, g, b, 255]
            };
            for pixel in a.chunks_exact_mut(4).chain(b.chunks_exact_mut(4)) {
                pixel.copy_from_slice(&ink);
            }
        }
    }
}

#[test]
fn race_pixels_preserve_mask_and_frame_boundaries() {
    let clear = [0; 4];
    let red = [240, 0, 0, 255];
    let blue = [0, 0, 200, 255];
    let mut sheet = [red, clear, clear, blue, clear, blue, clear, clear].concat();
    let source = sheet.clone();
    race_pixels(&mut sheet, 4);
    assert_eq!(sheet, source);
    let muted = [236, 0, 0, 255];
    let mut panel = [red, muted, red, blue, muted, red, blue, red].concat();
    race_pixels(&mut panel, 4);
    let mean = [238, 0, 0, 255];
    assert_eq!(
        panel,
        [mean, mean, red, blue, mean, mean, blue, red].concat()
    );
}

#[test]
#[ignore]
fn bake_cars() {
    const W: usize = 170;
    const H: usize = 136;
    for i in 0..CARS.len() {
        if let Ok(ids) = std::env::var("VIRAJ_BAKE_IDS") {
            if !ids.split(',').any(|s| s.parse() == Ok(i)) {
                continue;
            }
        }
        for (name, count, q, offset, parked) in [
            ("car", 320, 0.57735026, 0., false),
            ("turn", 192, 0.16, 2.46, true),
        ] {
            let mut pixels = vec![0; W * H * count * 4];
            for n in 0..count {
                let yaw = offset + TAU * n as f32 / count as f32;
                let mut s = Sprite::new(i, yaw, q);
                s.render(&Car::default(), 0.);
                // Check the full supersampled silhouette before cropping to
                // the atlas. This catches wing tips lost at oblique headings.
                let origin = MID as usize;
                let top = origin - 2 * 90;
                let left = origin - 2 * 85;
                assert!(
                    s.pixels.chunks_exact(N).enumerate().all(|(y, row)| {
                        let clear = |strip: &[(f32, Ink)]| strip.iter().all(|p| p.1 <= SHADOW);
                        if (top..top + 2 * H).contains(&y) {
                            clear(&row[..left]) && clear(&row[left + 2 * W..])
                        } else {
                            clear(row)
                        }
                    }),
                    "Clipped sprite {name}{i:02} at frame {n}"
                );
                for y in 0..H {
                    for x in 0..W {
                        let col = body_pixel(&s, x as i32 - 85, y as i32 - 90, parked);
                        if col == 0 {
                            continue;
                        }
                        let j = 4 * ((n / 16 * H + y) * 16 * W + (n % 16) * W + x);
                        let [_, r, g, b] = col.to_be_bytes();
                        pixels[j..j + 4].copy_from_slice(&[r, g, b, 255]);
                    }
                }
            }
            if !parked {
                race_pixels(&mut pixels, 16 * W);
            }
            export(
                &format!("drive/{name}{i:02}"),
                16 * W,
                H * count / 16,
                &pixels,
            );
        }
        println!("{} complete", crate::physics::CARS[i].name);
    }
}

// Isometric tire atlas. Each row is a steering direction. Two 32-cell
// animations use short and long exposures to avoid strobing at speed.
#[test]
#[ignore]
fn bake_wheels() {
    let mut sheet = vec![0u8; 2048 * 4096 * 4];
    for row in 0..128 {
        let yaw = TAU * row as f32 / 128.;
        let (sn, cs) = yaw.sin_cos();
        let up = 0.8164966;
        let q = 0.57735026;
        let side = cs.signum();
        for col in 0..64 {
            let fast = col >= 32;
            let turn = TAU * (col % 32) as f32 / 32.;
            let mut depth = [-9999.; 1024];
            let mut point = |x: f32, y: f32, z: f32, c: u32| {
                let u = (16. + x * cs - y * sn).floor() as usize;
                let v = (16. + (x * sn + y * cs) * q - z * up).floor() as usize;
                let d = (x * sn + y * cs) * up + z * q;
                if u >= 32 || v >= 32 || d < depth[u + v * 32] {
                    return;
                }
                depth[u + v * 32] = d;
                let j = ((row * 32 + v) * 2048 + col * 32 + u) * 4;
                let [_, r, g, b] = c.to_be_bytes();
                sheet[j..j + 4].copy_from_slice(&[r, g, b, 255]);
            };
            for k in 0..256 {
                let a = TAU * k as f32 / 256.;
                let (sz, cx) = a.sin_cos();
                let spin = a + turn;
                for t in -14..=14 {
                    let y = t as f32 / 3.;
                    let block = (spin * 18. + y.abs() * 0.72).sin();
                    let tyre = if sz < -0.5 {
                        0x15111c
                    } else if !fast && block > 0.15 {
                        0x453944
                    } else {
                        0x24202d
                    };
                    point(11.9 * cx, y, 11.9 * sz, tyre);
                }
                for k in 0..=36 {
                    let r = k as f32 / 3.;
                    let spoke = (spin * 5.).cos();
                    let c = if r > 11.5 {
                        0x161324
                    } else if r > 8.5 {
                        if r < 10.7 && r > 9.2 && (spin - 0.77).cos() > 0.92 {
                            if fast {
                                0x786052
                            } else {
                                0xe7be63
                            }
                        } else if sz > 0.2 {
                            0x383142
                        } else {
                            0x201c2b
                        }
                    } else if r > 7.5 {
                        BLACK
                    } else if r > 6.6 {
                        if sz > 0. {
                            WHITE
                        } else {
                            0xaaa1b2
                        }
                    } else if r < 1.6 {
                        RUBBER
                    } else if r < 2.6 {
                        SILVER
                    } else if fast {
                        blend(
                            0x736d7c,
                            0xefe9e6,
                            0.43 + 0.15 * spoke + 0.16 * (spin * 2.).cos(),
                        )
                    } else if spoke < -0.02 {
                        if r > 4.5 {
                            0x282534
                        } else {
                            0x484255
                        }
                    } else if spoke < 0.43 {
                        SILVER
                    } else {
                        WHITE
                    };
                    point(r * cx, 4.7 * side, r * sz, c);
                }
            }
        }
    }
    race_pixels(&mut sheet, 2048);
    export("wheel", 2048, 4096, &sheet);
}

#[test]
fn mirrored_headlight_pairs() {
    // Render the assembled front, not the lens alone. Compare with
    // an unlit body so the test cannot count white paint or decals.
    for id in 0..CARS.len() {
        for squash in [0.16, 0.57735026] {
            let mut s = Sprite::new(id, TAU * 0.25, squash);
            s.render(&Car::default(), 0.);
            let mut bare = Sprite::new(id, TAU * 0.25, squash);
            bare.lenses = false;
            bare.render(&Car::default(), 0.);
            let mut sides = [0usize; 2];
            for (p, &(depth, ink)) in s.pixels.iter().enumerate() {
                let (d, base) = bare.pixels[p];
                assert_eq!(depth, d);
                if ink != base {
                    assert!(base > SHADOW);
                    if ink >> 16 > 145 {
                        sides[(p % N >= N / 2) as usize] += 1;
                    }
                }
            }
            println!("car {id}, {squash}: {sides:?}");
            assert!(
                sides[0] > 18 && sides[0].abs_diff(sides[1]) < 10,
                "car {id}, {squash}: {sides:?}"
            );
        }
    }
}

#[test]
fn mirrored_rear_lamps() {
    for id in 0..CARS.len() {
        for squash in [0.16, 0.57735026] {
            let mut s = Sprite::new(id, -TAU * 0.25, squash);
            s.render(&Car::default(), 0.);
            let mut bare = Sprite::new(id, -TAU * 0.25, squash);
            bare.tails = false;
            bare.render(&Car::default(), 0.);
            let mut sides = [0usize; 2];
            for (p, &(depth, ink)) in s.pixels.iter().enumerate() {
                let (d, base) = bare.pixels[p];
                assert_eq!(depth, d);
                if ink != base && ink >> 16 > 145 && ((ink >> 8) & 255) < 115 {
                    assert!(base > SHADOW);
                    sides[(p % N >= N / 2) as usize] += 1;
                }
            }
            assert!(
                sides[0] > 18 && sides[0].abs_diff(sides[1]) < 12,
                "car {id}, {squash}: {sides:?}"
            );
        }
    }
}
