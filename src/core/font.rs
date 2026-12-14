use bevy::prelude::*;
pub use bevy::text::FontSource;
pub use bevy::ui::widget::TextShadow;

/// Path to the active game font inside `assets/`.
/// To swap to a different font, change this reference.
pub const DEFAULT_FONT_PATH: &str = "fonts/alkhemikal.ttf";

/// Alkhemikal has a smaller x-height / glyph footprint than condensed sans pixel fonts,
/// so scale spawned UI font sizes upward uniformly once per entity.
pub const ALKHEMIKAL_SIZE_SCALE: f32 = 1.3;

#[derive(Component)]
struct AlkhemikalScaled;

/// Shared game font handle available across all UI and HUD systems.
#[derive(Resource, Clone)]
pub struct AppFont {
    pub handle: Handle<Font>,
}

impl AppFont {
    pub fn source(&self) -> FontSource {
        FontSource::Handle(self.handle.clone())
    }
}

/// Standard crisp drop shadow for game text to guarantee readability on all backgrounds.
pub fn text_shadow_default() -> TextShadow {
    TextShadow {
        offset: Vec2::new(1.0, 1.0),
        color: Color::srgba(0.0, 0.0, 0.0, 0.85),
    }
}

impl FromWorld for AppFont {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        let handle: Handle<Font> = asset_server.load(DEFAULT_FONT_PATH);
        AppFont { handle }
    }
}

pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AppFont>()
            .add_systems(PostUpdate, scale_alkhemikal_fonts);
    }
}

fn scale_alkhemikal_fonts(
    mut commands: Commands,
    app_font: Res<AppFont>,
    mut query: Query<(Entity, &mut TextFont), Without<AlkhemikalScaled>>,
) {
    for (entity, mut text_font) in &mut query {
        if matches!(&text_font.font, FontSource::Handle(h) if *h == app_font.handle)
            && let FontSize::Px(px) = text_font.font_size
        {
            text_font.font_size = FontSize::Px((px * ALKHEMIKAL_SIZE_SCALE).round());
        }
        commands.entity(entity).insert(AlkhemikalScaled);
    }
}
