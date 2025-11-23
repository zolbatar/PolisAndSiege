use crate::lib::skia::Skia;
use crate::model::location::Location;
use skia_safe::{Color, Paint, PaintStyle, Path, Picture, PictureRecorder, Rect};

#[derive(Debug)]
pub struct TerritoryPolygon {
    pub path: Path,
    pub paint: Paint,
}

impl TerritoryPolygon {
    pub fn new(_skia: &mut Skia, colour: Color, locations: Vec<Location>) -> Self {
        // Paint
        let mut paint = Paint::default();
        paint.set_style(PaintStyle::Fill);
        paint.set_argb(255, 255, 0, 0);
        paint.set_color(colour);

        // Construct path
        let mut path = Path::new();
        path.move_to(locations[0].p);
        for location in locations.iter().skip(1) {
            path.line_to(location.p);
        }
        path.close();

        Self {
            path,
            paint,
        }
    }
}
