use resvg::{tiny_skia::Pixmap, usvg};
pub fn sprites() -> Vec<Pixmap> {
    let mut files = vec![include_str!("../art/cat.svg").to_string()];
    for blink in [false, true] {
        let eye = if blink {
            r##"<path d="M9 23q14 9 29 0" fill="none" stroke="#261f35" stroke-width="8" stroke-linecap="round"/>"##
        } else {
            r##"<ellipse cx="23" cy="21" rx="16" ry="21" fill="#261f35"/><circle cx="19" cy="13" r="5" fill="white"/><circle cx="28" cy="29" r="3" fill="#ff7854"/>"##
        };
        files.push(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="46">{eye}<g transform="translate(146 0)">{eye}</g></svg>"#));
    }
    files.push(include_str!("../art/deck.svg").into());
    for (fill, edge, glint) in [
        ("#fff4df", "#bcabc2", "#ffffff"),
        ("#59f6dc", "#23979c", "#d1fff6"),
        ("#413955", "#17162a", "#817899"),
        ("#ff9465", "#cb466a", "#fff2ac"),
    ] {
        files.push(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="72" height="64">
<rect x="2" y="3" width="68" height="59" rx="9" fill="{edge}" stroke="#1e192d" stroke-width="4"/>
<rect x="3" y="2" width="66" height="50" rx="8" fill="{fill}" stroke="#1e192d" stroke-width="4"/>
<path d="M13 11h45" stroke="{glint}" stroke-width="5" stroke-linecap="round"/></svg>"##
        ));
    }
    files.push(r##"<svg xmlns="http://www.w3.org/2000/svg" width="18" height="12"><ellipse cx="9" cy="6" rx="9" ry="6" fill="#fff2b4"/></svg>"##.into());
    files.push(include_str!("../art/paw.svg").into());
    files.push(include_str!("../art/tail.svg").into());
    files.push(r##"<svg xmlns="http://www.w3.org/2000/svg" width="42" height="25"><path d="M9 17L3 9M21 12V3M33 17L39 9" stroke="#ffe876" stroke-width="6" stroke-linecap="round"/></svg>"##.into());
    // Number 12 denotes a dynamically stretched sleeve in both renderers.
    files.push("<svg xmlns='http://www.w3.org/2000/svg' width='1' height='1'/>".into());
    for fill in ["#5b516c", "#62ffde", "#ff9968"] {
        files.push(format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="42" height="18"><rect x="2" y="2" width="38" height="14" rx="6" fill="{fill}" stroke="#211c32" stroke-width="4"/></svg>"##));
    }
    files.push(include_str!("../art/keys.svg").into());
    // Straight key banks and the wider O2Jam center key.
    for (width, face, base, shine) in [
        (82, "#fff4df", "#b7a4c7", "#ffffff"),
        (82, "#69f9de", "#1a998b", "#e6fffa"),
        (82, "#594e79", "#28213c", "#897da7"),
        (82, "#ff97be", "#c2467f", "#ffe5ef"),
        (144, "#fbbb54", "#b66844", "#ffe794"),
        (144, "#ffe976", "#ee8f4b", "#fffcd1"),
    ] {
        let w = width - 8;
        let end = width - 15;
        files.push(format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="104">
    <g stroke="#211c32" stroke-width="6"><rect x="4" y="4" width="{w}" height="96" rx="11" fill="{base}"/><rect x="4" y="4" width="{w}" height="80" rx="11" fill="{face}"/></g>
    <path d="M15 15H{end}" stroke="{shine}" stroke-width="6" stroke-linecap="round"/></svg>"##));
    }
    files
        .iter()
        .map(|s| {
            let tree = usvg::Tree::from_str(s, &usvg::Options::default()).expect("embedded SVG");
            let size = tree.size().to_int_size();
            let mut pix = Pixmap::new(size.width() * 2, size.height() * 2).expect("sprite size");
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_scale(2., 2.),
                &mut pix.as_mut(),
            );
            pix
        })
        .collect()
}
