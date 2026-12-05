use lamina_core::{AlbumLook, Border, Mm, PhotoId, Project, Rgb};

use super::common::Base;
use lamina_editor::new_project::AlbumStyle;

/// Fundo cinza, espaço de 4 mm, borda de 0,5 mm branca e cantos de 2 mm.
pub fn style() -> AlbumStyle {
    AlbumStyle {
        look: AlbumLook {
            background: Rgb {
                r: 128,
                g: 128,
                b: 128,
            },
            border: Border {
                width: Mm(0.5),
                color: Rgb::WHITE,
            },
            radius: Mm(2.0),
        },
        gap: Mm(4.0),
        ..AlbumStyle::default()
    }
}

pub fn blank(base: &Base) -> Project {
    let request = lamina_editor::NewAlbum {
        build: false,
        style: style(),
        ..base.new_album(None)
    };
    lamina_editor::create_album(&request, &base.cache(), &|_| {})
        .unwrap()
        .0
        .project
}

pub fn photos_by_spread(project: &Project) -> Vec<Vec<PhotoId>> {
    (0..project.spreads.len())
        .map(|index| lamina_editor::edits::spread_photos(project, index))
        .collect()
}
