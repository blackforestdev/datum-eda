//! A flashed corner-selected roundrect. Internal clear primitives belong to
//! the aperture itself; neighbouring copper flashes remain independent.
pub fn chamfer_macro(code: usize, mask: u8, rounded: bool) -> String {
    let mut out = format!(
        "%AMDatumChamfer{code}M{mask}R{}*\n21,1,$1,$2,0,0,0*\n",
        u8::from(rounded)
    );
    let corners = [
        ("0-$1/2", "0-$2/2", "+", "+"),
        ("$1/2", "0-$2/2", "-", "+"),
        ("$1/2", "$2/2", "-", "-"),
        ("0-$1/2", "$2/2", "+", "-"),
    ];
    if rounded {
        // Remove the corner squares first, then restore the exact round arcs.
        for (i, (x, y, sx, sy)) in corners.iter().enumerate() {
            if mask & (1 << i) == 0 {
                out.push_str(&format!("21,0,$3,$3,{x}{sx}$3/2,{y}{sy}$3/2,0*\n"));
            }
        }
        for (i, (x, y, sx, sy)) in corners.iter().enumerate() {
            if mask & (1 << i) == 0 {
                out.push_str(&format!("1,1,2x$3,{x}{sx}$3,{y}{sy}$3,0*\n"));
            }
        }
    }
    for (i, (x, y, sx, sy)) in corners.iter().enumerate() {
        if mask & (1 << i) != 0 {
            out.push_str(&format!(
                "4,0,3,{x},{y},{x}{sx}$4,{y},{x},{y}{sy}$4,{x},{y},0*\n"
            ));
        }
    }
    out.push('%');
    out
}
