//! Orthographic game camera for the Steam library. Reuses the actual
//! shoggoth mesh, neural priors, colours and pose instead of a separate image.
use crate::{
    economy::{Game, Save},
    geometry::{Mesh, V},
    nets::Net,
    pip::Pip,
};
use std::{fmt::Write, fs};

fn render(w: i32, h: i32, kind: &str) -> String {
    let game = Game::new(Save {
        tier: 4,
        wants: 3,
        active_ticks: 116,
        ..Save::default()
    });
    let camera = V(0.5, 98.62, -3.5);
    let p = Pip::pose(&game, camera, 5.8, 0.0);
    let f = p.frame;
    let mut m = Mesh::new(camera);
    p.draw(&mut m);
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">
    <defs>
    <radialGradient id="bg" cx="55%" cy="42%" r="74%">
    <stop stop-color="#216069"/><stop offset=".56" stop-color="#12283f"/><stop offset="1" stop-color="#090e21"/>
    </radialGradient>
    <linearGradient id="sun" x1="0" x2="0.25" y1="0" y2="1">
    <stop stop-color="#ffdf8a"/><stop offset="1" stop-color="#fb8056"/></linearGradient>
    </defs>"##
    );
    let wide = kind == "wide";
    let hero = kind == "hero";
    let icon = kind == "icon";
    let (ox, oy, unit) = match kind {
        "icon" => (256., 256., 177.),
        "wide" => (668., 199., 108.),
        "hero" => (2620., 600., 355.),
        _ => (300., 338., 139.),
    };
    if icon {
        writeln!(
            &mut svg,
            r##"<rect width="512" height="512" rx="100" fill="url(#bg)"/>"##
        )
        .unwrap();
    } else {
        writeln!(
            &mut svg,
            r##"<rect width="100%" height="100%" fill="url(#bg)"/>"##
        )
        .unwrap();
    }
    for i in 0..if icon { 0 } else { 540 } {
        let [a, b] = Net::Aurora.draw(i);
        let x = (a as f64 * 0.5 + 0.50) * w as f64;
        let y = (b as f64 * 0.48 + 0.50) * h as f64;
        let opacity = 0.15 + 0.54 * (i % 7) as f64 / 6.;
        let r = (i % 3 + 1) as f64 * unit / 280.;
        writeln!(&mut svg,r##"<circle cx="{x:.1}" cy="{y:.1}" r="{r:.2}" fill="#9dfff1" opacity="{opacity:.2}"/>"##).unwrap();
    }
    let mut dial = String::new();
    for (r, size, dash, colour) in [
        (1.54, 0.012, "", "#ffbd74"),
        (1.65, 0.038, "6 12", "#81ead0"),
        (1.71, 0.005, "", "#a7e3dd"),
    ] {
        let spaced = if dash.is_empty() {
            String::new()
        } else {
            format!("stroke-dasharray='{dash}'")
        };
        writeln!(&mut dial,r##"<circle cx="{ox}" cy="{oy}" r="{}" stroke-width="{}" fill="none" stroke="{colour}" opacity="0.75" {spaced}/>"##,unit*r,unit*size).unwrap();
    }
    if !icon {
        svg.push_str(&dial);
    }
    for q in m.quads {
        let mut pts = String::new();
        for pt in q.corners {
            let v = V::from(pt) - f.o;
            let x = ox + v.dot(f.u) * unit / p.r;
            let y = oy - v.dot(f.v) * unit / p.r;
            write!(&mut pts, "{x:.2},{y:.2} ").unwrap();
        }
        let hex = q.color & 0xffffff;
        let opacity = (q.color >> 24) as f64 / 255.;
        writeln!(&mut svg,r##"<polygon points="{pts}" fill="#{hex:06x}" stroke="#{hex:06x}" stroke-linejoin="round" stroke-width="0.9" opacity="{opacity:.3}"/>"##).unwrap();
    }
    if !icon && !hero {
        let (center, base, sm, big) = if wide {
            (222, 198, 44, 82)
        } else {
            (300, 703, 57, 106)
        };
        let tab = if wide { base - sm - 45 } else { 64 };
        let title = base + big;
        writeln!(&mut svg,r##"<g font-family="Lato" font-weight="900" text-anchor="middle">
        <text x="{center}" y="{tab}" font-size="18" letter-spacing="7" fill="#8ce9da">ONE BLOCK</text>
        <text x="{center}" y="{base}" font-size="{sm}" letter-spacing="1.5" fill="#fff3da">SINGULARITY</text>
        <text x="{center}" y="{title}" font-size="{big}" letter-spacing="1" fill="url(#sun)">WORKS</text></g>"##).unwrap();
    }
    svg.push_str("</svg>");
    svg
}

#[test]
#[ignore = "run explicitly to draw the shortcut art"]
fn library() {
    fs::create_dir_all("target/art").unwrap();
    for (w, h, kind) in [
        (512, 512, "icon"),
        (600, 900, "portrait"),
        (920, 430, "wide"),
        (3840, 1240, "hero"),
    ] {
        fs::write(format!("target/art/{kind}.svg"), render(w, h, kind)).unwrap();
    }
}
