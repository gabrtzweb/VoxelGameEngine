use bevy::prelude::*;
pub use bevy::text::FontSource;
pub use bevy::ui::widget::TextShadow;

/// Heading font: titles, logo and large text. Decorative, pixelated medieval serif.
pub const HEADING_FONT_PATH: &str = "fonts/alkhemikal.ttf";
/// Body font: item names, settings, inventory and regular paragraphs. Clean, readable serif.
pub const BODY_FONT_PATH: &str = "fonts/crimson_pro.ttf";

/// Alkhemikal has a smaller x-height / glyph footprint, so scale spawned UI font sizes upward.
pub const HEADING_SIZE_SCALE: f32 = 1.3;
/// Crimson Pro runs small for its nominal size too; tweak after visual testing.
pub const BODY_SIZE_SCALE: f32 = 1.1;

/// Marker so each text entity is scaled only once.
#[derive(Component)]
struct FontScaled;

/// Shared game font handles available across all UI and HUD systems.
#[derive(Resource, Clone)]
pub struct AppFont {
    pub heading: Handle<Font>,
    pub body: Handle<Font>,
}

impl AppFont {
    /// Font for titles, logo and large text.
    pub fn heading(&self) -> FontSource {
        FontSource::Handle(self.heading.clone())
    }

    /// Font for regular text (default).
    pub fn body(&self) -> FontSource {
        FontSource::Handle(self.body.clone())
    }

    /// Default UI font. Alias of [`AppFont::body`]; use [`AppFont::heading`] for titles.
    pub fn source(&self) -> FontSource {
        self.body()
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
        AppFont {
            heading: asset_server.load(HEADING_FONT_PATH),
            body: asset_server.load(BODY_FONT_PATH),
        }
    }
}

pub struct FontPlugin;

impl Plugin for FontPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AppFont>()
            .add_systems(PostUpdate, scale_fonts);
    }
}

fn scale_fonts(
    mut commands: Commands,
    app_font: Res<AppFont>,
    mut query: Query<(Entity, &mut TextFont), Without<FontScaled>>,
) {
    for (entity, mut text_font) in &mut query {
        let scale = match &text_font.font {
            FontSource::Handle(h) if *h == app_font.heading => Some(HEADING_SIZE_SCALE),
            FontSource::Handle(h) if *h == app_font.body => Some(BODY_SIZE_SCALE),
            _ => None,
        };
        if let Some(scale) = scale
            && let FontSize::Px(px) = text_font.font_size
        {
            text_font.font_size = FontSize::Px((px * scale).round());
        }
        commands.entity(entity).insert(FontScaled);
    }
}
