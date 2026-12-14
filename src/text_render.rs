use image::{Rgba, RgbaImage};

pub struct EmojiItem {
    pub glyph: &'static str,
    pub keywords: &'static str,
}

pub struct EmojiCategory {
    pub icon: &'static str,
    pub name_en: &'static str,
    pub name_es: &'static str,
    pub items: &'static [EmojiItem],
}

pub const EMOJI_CATEGORIES: &[EmojiCategory] = &[
    EmojiCategory {
        icon: "😀",
        name_en: "Smileys",
        name_es: "Caras",
        items: &[
            EmojiItem { glyph: "😀", keywords: "smile happy grin feliz sonrisa" },
            EmojiItem { glyph: "😃", keywords: "smile happy big feliz sonrisa" },
            EmojiItem { glyph: "😄", keywords: "smile laugh happy feliz risa" },
            EmojiItem { glyph: "😁", keywords: "grin teeth happy sonrisa" },
            EmojiItem { glyph: "😆", keywords: "laugh xd risa carcajada" },
            EmojiItem { glyph: "😅", keywords: "sweat laugh nervous sudor risa" },
            EmojiItem { glyph: "🤣", keywords: "rofl laugh lol risa llorar" },
            EmojiItem { glyph: "😂", keywords: "joy tears laugh lol risa llorar" },
            EmojiItem { glyph: "🙂", keywords: "slightly smile ok sonrisa" },
            EmojiItem { glyph: "🙃", keywords: "upside down ironic al reves" },
            EmojiItem { glyph: "😉", keywords: "wink guino" },
            EmojiItem { glyph: "😊", keywords: "blush smile sonrojo feliz" },
            EmojiItem { glyph: "😇", keywords: "angel halo inocente" },
            EmojiItem { glyph: "🥰", keywords: "love hearts enamorado amor" },
            EmojiItem { glyph: "😍", keywords: "heart eyes love enamorado amor" },
            EmojiItem { glyph: "🤩", keywords: "star struck wow estrella" },
            EmojiItem { glyph: "😘", keywords: "kiss beso amor" },
            EmojiItem { glyph: "😋", keywords: "yum delicious rico lengua" },
            EmojiItem { glyph: "😛", keywords: "tongue lengua broma" },
            EmojiItem { glyph: "😜", keywords: "wink tongue loco broma" },
            EmojiItem { glyph: "🤪", keywords: "zany crazy loco" },
            EmojiItem { glyph: "🤨", keywords: "raised eyebrow duda sospecha" },
            EmojiItem { glyph: "🧐", keywords: "monocle inspect investigar" },
            EmojiItem { glyph: "🤓", keywords: "nerd glasses lentes" },
            EmojiItem { glyph: "😎", keywords: "cool sunglasses gafas genio" },
            EmojiItem { glyph: "🥸", keywords: "disguise disfraz" },
            EmojiItem { glyph: "🥳", keywords: "party celebrate fiesta cumple" },
            EmojiItem { glyph: "😏", keywords: "smirk picaro" },
            EmojiItem { glyph: "😒", keywords: "unamused aburrido" },
            EmojiItem { glyph: "😞", keywords: "disappointed triste" },
            EmojiItem { glyph: "😔", keywords: "pensive triste pensativo" },
            EmojiItem { glyph: "😟", keywords: "worried preocupado" },
            EmojiItem { glyph: "😕", keywords: "confused confundido" },
            EmojiItem { glyph: "🥺", keywords: "pleading puppy eyes por favor" },
            EmojiItem { glyph: "😢", keywords: "cry sad tear llorar triste" },
            EmojiItem { glyph: "😭", keywords: "sob cry llorar mucho" },
            EmojiItem { glyph: "😤", keywords: "triumph huff enojado" },
            EmojiItem { glyph: "😠", keywords: "angry enojado" },
            EmojiItem { glyph: "😡", keywords: "rage mad furioso enojado" },
            EmojiItem { glyph: "🤬", keywords: "swear curse insulto furioso" },
            EmojiItem { glyph: "🤯", keywords: "mind blown explode cabeza" },
            EmojiItem { glyph: "😳", keywords: "flushed sonrojado sorpresa" },
            EmojiItem { glyph: "🥵", keywords: "hot heat calor" },
            EmojiItem { glyph: "🥶", keywords: "cold freeze frio" },
            EmojiItem { glyph: "😱", keywords: "scream fear miedo susto" },
            EmojiItem { glyph: "🤔", keywords: "thinking hmm pensar duda" },
            EmojiItem { glyph: "🤫", keywords: "shush quiet silencio" },
            EmojiItem { glyph: "🤭", keywords: "giggle oops risa" },
            EmojiItem { glyph: "🤗", keywords: "hug abrazo" },
            EmojiItem { glyph: "😴", keywords: "sleep zzz dormir" },
            EmojiItem { glyph: "🤮", keywords: "vomit sick asco" },
            EmojiItem { glyph: "😷", keywords: "mask sick barbijo enfermo" },
            EmojiItem { glyph: "🤑", keywords: "money rich dinero plata" },
            EmojiItem { glyph: "🤠", keywords: "cowboy vaquero" },
            EmojiItem { glyph: "😈", keywords: "devil diablo" },
            EmojiItem { glyph: "👻", keywords: "ghost fantasma" },
            EmojiItem { glyph: "💀", keywords: "skull dead calavera" },
            EmojiItem { glyph: "👽", keywords: "alien extraterrestre" },
            EmojiItem { glyph: "🤖", keywords: "robot bot ia" },
            EmojiItem { glyph: "💩", keywords: "poop caca" },
        ],
    },
    EmojiCategory {
        icon: "👍",
        name_en: "Gestures",
        name_es: "Gestos",
        items: &[
            EmojiItem { glyph: "👋", keywords: "wave hello bye hola chau" },
            EmojiItem { glyph: "🤚", keywords: "hand stop mano" },
            EmojiItem { glyph: "✋", keywords: "raised hand stop alto" },
            EmojiItem { glyph: "👌", keywords: "ok perfect bien" },
            EmojiItem { glyph: "🤌", keywords: "pinched fingers italiano" },
            EmojiItem { glyph: "🤏", keywords: "pinch small poquito" },
            EmojiItem { glyph: "✌️", keywords: "peace victory paz" },
            EmojiItem { glyph: "🤞", keywords: "crossed fingers suerte" },
            EmojiItem { glyph: "🤟", keywords: "love you rock" },
            EmojiItem { glyph: "🤘", keywords: "rock metal" },
            EmojiItem { glyph: "🤙", keywords: "call me shaka llamar" },
            EmojiItem { glyph: "👈", keywords: "point left izquierda" },
            EmojiItem { glyph: "👉", keywords: "point right derecha" },
            EmojiItem { glyph: "👆", keywords: "point up arriba" },
            EmojiItem { glyph: "👇", keywords: "point down abajo" },
            EmojiItem { glyph: "☝️", keywords: "index up uno idea" },
            EmojiItem { glyph: "👍", keywords: "thumbs up like bien ok" },
            EmojiItem { glyph: "👎", keywords: "thumbs down dislike mal" },
            EmojiItem { glyph: "✊", keywords: "fist puno fuerza" },
            EmojiItem { glyph: "👊", keywords: "punch bump golpe" },
            EmojiItem { glyph: "👏", keywords: "clap applause aplauso" },
            EmojiItem { glyph: "🙌", keywords: "hands up celebrate festejar" },
            EmojiItem { glyph: "👐", keywords: "open hands manos" },
            EmojiItem { glyph: "🤝", keywords: "handshake deal acuerdo" },
            EmojiItem { glyph: "🙏", keywords: "pray please thanks gracias por favor" },
            EmojiItem { glyph: "✍️", keywords: "write escribir" },
            EmojiItem { glyph: "💪", keywords: "muscle strong fuerza gym" },
            EmojiItem { glyph: "👀", keywords: "eyes look mirar ojos" },
            EmojiItem { glyph: "👁️", keywords: "eye ojo" },
            EmojiItem { glyph: "🧠", keywords: "brain cerebro mente" },
        ],
    },
    EmojiCategory {
        icon: "❤️",
        name_en: "Hearts",
        name_es: "Corazones",
        items: &[
            EmojiItem { glyph: "❤️", keywords: "red heart love corazon rojo amor" },
            EmojiItem { glyph: "🧡", keywords: "orange heart corazon naranja" },
            EmojiItem { glyph: "💛", keywords: "yellow heart corazon amarillo" },
            EmojiItem { glyph: "💚", keywords: "green heart corazon verde" },
            EmojiItem { glyph: "💙", keywords: "blue heart corazon azul" },
            EmojiItem { glyph: "💜", keywords: "purple heart corazon violeta" },
            EmojiItem { glyph: "🖤", keywords: "black heart corazon negro" },
            EmojiItem { glyph: "🤍", keywords: "white heart corazon blanco" },
            EmojiItem { glyph: "🤎", keywords: "brown heart corazon marron" },
            EmojiItem { glyph: "💔", keywords: "broken heart corazon roto" },
            EmojiItem { glyph: "❣️", keywords: "heart exclamation corazon" },
            EmojiItem { glyph: "💕", keywords: "two hearts corazones" },
            EmojiItem { glyph: "💞", keywords: "revolving hearts corazones" },
            EmojiItem { glyph: "💓", keywords: "beating heart latido" },
            EmojiItem { glyph: "💗", keywords: "growing heart corazon" },
            EmojiItem { glyph: "💖", keywords: "sparkling heart brillo" },
            EmojiItem { glyph: "💘", keywords: "arrow heart cupido" },
            EmojiItem { glyph: "💝", keywords: "gift heart regalo" },
            EmojiItem { glyph: "🔥", keywords: "fire hot lit fuego" },
            EmojiItem { glyph: "⭐", keywords: "star estrella" },
            EmojiItem { glyph: "🌟", keywords: "glowing star estrella brillo" },
            EmojiItem { glyph: "✨", keywords: "sparkles magic brillo magia" },
            EmojiItem { glyph: "💥", keywords: "boom explosion choque" },
            EmojiItem { glyph: "💫", keywords: "dizzy star estrella" },
            EmojiItem { glyph: "💬", keywords: "speech bubble comentario chat" },
            EmojiItem { glyph: "💭", keywords: "thought bubble pensar" },
            EmojiItem { glyph: "👑", keywords: "crown king queen corona rey" },
            EmojiItem { glyph: "💎", keywords: "gem diamond diamante" },
        ],
    },
    EmojiCategory {
        icon: "✅",
        name_en: "Symbols",
        name_es: "Señales",
        items: &[
            EmojiItem { glyph: "✅", keywords: "check ok done tilde listo" },
            EmojiItem { glyph: "❌", keywords: "cross x no error cancelar" },
            EmojiItem { glyph: "⭕", keywords: "circle red circulo" },
            EmojiItem { glyph: "🚫", keywords: "prohibited no prohibido" },
            EmojiItem { glyph: "💯", keywords: "100 hundred cien perfecto" },
            EmojiItem { glyph: "❗", keywords: "exclamation alert alerta" },
            EmojiItem { glyph: "❓", keywords: "question pregunta duda" },
            EmojiItem { glyph: "‼️", keywords: "double exclamation importante" },
            EmojiItem { glyph: "⁉️", keywords: "exclamation question sorpresa" },
            EmojiItem { glyph: "⚠️", keywords: "warning caution alerta peligro" },
            EmojiItem { glyph: "🔴", keywords: "red circle rojo" },
            EmojiItem { glyph: "🟠", keywords: "orange circle naranja" },
            EmojiItem { glyph: "🟡", keywords: "yellow circle amarillo" },
            EmojiItem { glyph: "🟢", keywords: "green circle verde" },
            EmojiItem { glyph: "🔵", keywords: "blue circle azul" },
            EmojiItem { glyph: "🟣", keywords: "purple circle violeta" },
            EmojiItem { glyph: "⚫", keywords: "black circle negro" },
            EmojiItem { glyph: "⚪", keywords: "white circle blanco" },
            EmojiItem { glyph: "⬆️", keywords: "arrow up flecha arriba" },
            EmojiItem { glyph: "↗️", keywords: "arrow up right flecha" },
            EmojiItem { glyph: "➡️", keywords: "arrow right flecha derecha" },
            EmojiItem { glyph: "↘️", keywords: "arrow down right flecha" },
            EmojiItem { glyph: "⬇️", keywords: "arrow down flecha abajo" },
            EmojiItem { glyph: "↙️", keywords: "arrow down left flecha" },
            EmojiItem { glyph: "⬅️", keywords: "arrow left flecha izquierda" },
            EmojiItem { glyph: "↖️", keywords: "arrow up left flecha" },
            EmojiItem { glyph: "🔄", keywords: "refresh cycle recargar" },
            EmojiItem { glyph: "♻️", keywords: "recycle reciclar" },
            EmojiItem { glyph: "🆕", keywords: "new nuevo" },
            EmojiItem { glyph: "🆓", keywords: "free gratis" },
            EmojiItem { glyph: "🆘", keywords: "sos ayuda" },
            EmojiItem { glyph: "ℹ️", keywords: "info informacion" },
        ],
    },
    EmojiCategory {
        icon: "🌿",
        name_en: "Nature",
        name_es: "Naturaleza",
        items: &[
            EmojiItem { glyph: "🐶", keywords: "dog perro" },
            EmojiItem { glyph: "🐱", keywords: "cat gato" },
            EmojiItem { glyph: "🐭", keywords: "mouse raton" },
            EmojiItem { glyph: "🐰", keywords: "rabbit conejo" },
            EmojiItem { glyph: "🦊", keywords: "fox zorro" },
            EmojiItem { glyph: "🐻", keywords: "bear oso" },
            EmojiItem { glyph: "🐼", keywords: "panda oso" },
            EmojiItem { glyph: "🦁", keywords: "lion leon" },
            EmojiItem { glyph: "🐯", keywords: "tiger tigre" },
            EmojiItem { glyph: "🐵", keywords: "monkey mono" },
            EmojiItem { glyph: "🦄", keywords: "unicorn unicornio" },
            EmojiItem { glyph: "🐝", keywords: "bee abeja" },
            EmojiItem { glyph: "🦋", keywords: "butterfly mariposa" },
            EmojiItem { glyph: "🐢", keywords: "turtle tortuga" },
            EmojiItem { glyph: "🐬", keywords: "dolphin delfin" },
            EmojiItem { glyph: "🦈", keywords: "shark tiburon" },
            EmojiItem { glyph: "🦅", keywords: "eagle aguila" },
            EmojiItem { glyph: "🐧", keywords: "penguin pinguino" },
            EmojiItem { glyph: "🌸", keywords: "cherry blossom flor" },
            EmojiItem { glyph: "🌹", keywords: "rose rosa flor" },
            EmojiItem { glyph: "🌻", keywords: "sunflower girasol" },
            EmojiItem { glyph: "🌷", keywords: "tulip tulipan" },
            EmojiItem { glyph: "🌲", keywords: "tree pino arbol" },
            EmojiItem { glyph: "🌴", keywords: "palm tree palmera" },
            EmojiItem { glyph: "🌵", keywords: "cactus" },
            EmojiItem { glyph: "🍀", keywords: "clover trebol suerte" },
            EmojiItem { glyph: "☀️", keywords: "sun sol" },
            EmojiItem { glyph: "🌙", keywords: "moon luna" },
            EmojiItem { glyph: "🌈", keywords: "rainbow arcoiris" },
            EmojiItem { glyph: "⚡", keywords: "lightning rayo energia" },
            EmojiItem { glyph: "❄️", keywords: "snow frio nieve" },
            EmojiItem { glyph: "🌊", keywords: "wave ola mar" },
            EmojiItem { glyph: "🌍", keywords: "earth world mundo tierra" },
        ],
    },
    EmojiCategory {
        icon: "🍕",
        name_en: "Food",
        name_es: "Comida",
        items: &[
            EmojiItem { glyph: "🍎", keywords: "apple manzana" },
            EmojiItem { glyph: "🍌", keywords: "banana platano" },
            EmojiItem { glyph: "🍓", keywords: "strawberry frutilla fresa" },
            EmojiItem { glyph: "🍉", keywords: "watermelon sandia" },
            EmojiItem { glyph: "🥑", keywords: "avocado palta aguacate" },
            EmojiItem { glyph: "🍕", keywords: "pizza" },
            EmojiItem { glyph: "🍔", keywords: "burger hamburguesa" },
            EmojiItem { glyph: "🍟", keywords: "fries papas fritas" },
            EmojiItem { glyph: "🌭", keywords: "hotdog pancho" },
            EmojiItem { glyph: "🌮", keywords: "taco" },
            EmojiItem { glyph: "🍣", keywords: "sushi" },
            EmojiItem { glyph: "🥩", keywords: "steak carne asado" },
            EmojiItem { glyph: "🍩", keywords: "donut dona" },
            EmojiItem { glyph: "🍪", keywords: "cookie galleta" },
            EmojiItem { glyph: "🎂", keywords: "birthday cake torta cumple" },
            EmojiItem { glyph: "🍰", keywords: "cake torta pastel" },
            EmojiItem { glyph: "🍫", keywords: "chocolate" },
            EmojiItem { glyph: "🍿", keywords: "popcorn pochoclo cine" },
            EmojiItem { glyph: "🍦", keywords: "ice cream helado" },
            EmojiItem { glyph: "☕", keywords: "coffee cafe" },
            EmojiItem { glyph: "🧉", keywords: "mate argentina" },
            EmojiItem { glyph: "🍺", keywords: "beer cerveza birra" },
            EmojiItem { glyph: "🍻", keywords: "cheers brindis cerveza" },
            EmojiItem { glyph: "🍷", keywords: "wine vino" },
            EmojiItem { glyph: "🥂", keywords: "champagne brindis" },
            EmojiItem { glyph: "🍹", keywords: "cocktail trago" },
        ],
    },
    EmojiCategory {
        icon: "🎉",
        name_en: "Objects",
        name_es: "Objetos",
        items: &[
            EmojiItem { glyph: "🎉", keywords: "party popper fiesta celebrar" },
            EmojiItem { glyph: "🎊", keywords: "confetti fiesta" },
            EmojiItem { glyph: "🎈", keywords: "balloon globo" },
            EmojiItem { glyph: "🎁", keywords: "gift present regalo" },
            EmojiItem { glyph: "🏆", keywords: "trophy premio copa" },
            EmojiItem { glyph: "🥇", keywords: "gold medal oro primero" },
            EmojiItem { glyph: "⚽", keywords: "soccer football futbol" },
            EmojiItem { glyph: "🏀", keywords: "basketball basquet" },
            EmojiItem { glyph: "🚴", keywords: "cycling bike bici ciclismo" },
            EmojiItem { glyph: "🏃", keywords: "running correr" },
            EmojiItem { glyph: "🎯", keywords: "target bullseye objetivo" },
            EmojiItem { glyph: "🎮", keywords: "gaming controller juego" },
            EmojiItem { glyph: "🎵", keywords: "music note musica" },
            EmojiItem { glyph: "🎸", keywords: "guitar guitarra" },
            EmojiItem { glyph: "🎬", keywords: "movie clapper cine video" },
            EmojiItem { glyph: "📷", keywords: "camera foto camara" },
            EmojiItem { glyph: "📸", keywords: "camera flash foto" },
            EmojiItem { glyph: "💡", keywords: "bulb idea luz" },
            EmojiItem { glyph: "📌", keywords: "pushpin pin fijar" },
            EmojiItem { glyph: "📍", keywords: "location pin mapa ubicacion" },
            EmojiItem { glyph: "📱", keywords: "phone celular telefono" },
            EmojiItem { glyph: "💻", keywords: "laptop computadora pc" },
            EmojiItem { glyph: "🔑", keywords: "key llave" },
            EmojiItem { glyph: "🔒", keywords: "lock candado seguro" },
            EmojiItem { glyph: "🔓", keywords: "unlock abierto" },
            EmojiItem { glyph: "🔧", keywords: "wrench herramienta" },
            EmojiItem { glyph: "⚙️", keywords: "gear config ajuste" },
            EmojiItem { glyph: "✂️", keywords: "scissors tijera cortar" },
            EmojiItem { glyph: "📝", keywords: "memo note nota" },
            EmojiItem { glyph: "💰", keywords: "money bag dinero plata" },
            EmojiItem { glyph: "💵", keywords: "dollar billete dinero" },
            EmojiItem { glyph: "⏰", keywords: "alarm clock reloj hora" },
        ],
    },
    EmojiCategory {
        icon: "🚀",
        name_en: "Travel",
        name_es: "Viajes",
        items: &[
            EmojiItem { glyph: "🚀", keywords: "rocket cohete lanzar" },
            EmojiItem { glyph: "✈️", keywords: "airplane avion viaje" },
            EmojiItem { glyph: "🚗", keywords: "car auto coche" },
            EmojiItem { glyph: "🏎️", keywords: "race car carreras" },
            EmojiItem { glyph: "🏍️", keywords: "motorcycle moto" },
            EmojiItem { glyph: "🚲", keywords: "bicycle bici" },
            EmojiItem { glyph: "🚌", keywords: "bus colectivo" },
            EmojiItem { glyph: "🚆", keywords: "train tren" },
            EmojiItem { glyph: "⛵", keywords: "sailboat velero barco" },
            EmojiItem { glyph: "🚢", keywords: "ship crucero barco" },
            EmojiItem { glyph: "🗺️", keywords: "map mapa" },
            EmojiItem { glyph: "🧭", keywords: "compass brujula" },
            EmojiItem { glyph: "🏔️", keywords: "mountain montana" },
            EmojiItem { glyph: "🏖️", keywords: "beach playa" },
            EmojiItem { glyph: "🏕️", keywords: "camping carpa" },
            EmojiItem { glyph: "🏠", keywords: "house casa hogar" },
            EmojiItem { glyph: "🏢", keywords: "office edificio trabajo" },
            EmojiItem { glyph: "🏟️", keywords: "stadium estadio" },
            EmojiItem { glyph: "🗽", keywords: "statue liberty nueva york" },
            EmojiItem { glyph: "🗼", keywords: "tower torre" },
        ],
    },
];

/// Alpha-blend `src` over `dst` at `(dst_x, dst_y)` (can be negative / partially out of bounds).
pub fn composite_rgba(dst: &mut RgbaImage, src: &RgbaImage, dst_x: i32, dst_y: i32) {
    let (dw, dh) = dst.dimensions();
    let (sw, sh) = src.dimensions();
    for sy in 0..sh {
        let ty = dst_y + sy as i32;
        if ty < 0 || ty >= dh as i32 {
            continue;
        }
        for sx in 0..sw {
            let tx = dst_x + sx as i32;
            if tx < 0 || tx >= dw as i32 {
                continue;
            }
            let sp = src.get_pixel(sx, sy);
            let sa = sp[3] as f32 / 255.0;
            if sa <= 0.0 {
                continue;
            }
            let dp = dst.get_pixel(tx as u32, ty as u32);
            let da = dp[3] as f32 / 255.0;
            let out_a = sa + da * (1.0 - sa);
            if out_a <= 0.0 {
                continue;
            }
            let r = ((sp[0] as f32 * sa + dp[0] as f32 * da * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8;
            let g = ((sp[1] as f32 * sa + dp[1] as f32 * da * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8;
            let b = ((sp[2] as f32 * sa + dp[2] as f32 * da * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8;
            let a = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
            dst.put_pixel(tx as u32, ty as u32, Rgba([r, g, b, a]));
        }
    }
}

/// Renders text or full-color Windows emojis onto a tight transparent RGBA bitmap using Direct2D + DirectWrite.
#[cfg(windows)]
pub fn render_text_bitmap(
    text: &str,
    font_size_px: f32,
    color: [u8; 4],
    is_emoji: bool,
) -> Result<RgbaImage, String> {
    use windows::core::{PCWSTR, HSTRING};
    use windows::Win32::Graphics::Direct2D::Common::{D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT, D2D_POINT_2F};
    use windows::Win32::Graphics::Direct2D::{
        D2D1CreateFactory, ID2D1Factory, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_RENDER_TARGET_PROPERTIES,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWriteCreateFactory, IDWriteFactory, DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL,
        DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
        DWRITE_TEXT_METRICS,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
        WICBitmapCacheOnLoad, WICRect,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };

    if text.trim().is_empty() {
        return Err("Empty text".to_string());
    }

    let font_size = font_size_px.clamp(10.0, 512.0);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let wic_factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("WIC factory error: {e}"))?;

        let d2d_factory: ID2D1Factory =
            D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                .map_err(|e| format!("D2D1 factory error: {e}"))?;

        let dwrite_factory: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
            .map_err(|e| format!("DirectWrite factory error: {e}"))?;

        let family = if is_emoji {
            HSTRING::from("Segoe UI Emoji")
        } else {
            HSTRING::from("Segoe UI")
        };
        let locale = HSTRING::from("en-us");
        let weight = if is_emoji {
            DWRITE_FONT_WEIGHT_NORMAL
        } else {
            DWRITE_FONT_WEIGHT_BOLD
        };

        let text_format = dwrite_factory
            .CreateTextFormat(
                PCWSTR(family.as_ptr()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                font_size,
                PCWSTR(locale.as_ptr()),
            )
            .map_err(|e| format!("CreateTextFormat error: {e}"))?;

        let wide_text: Vec<u16> = text.encode_utf16().collect();
        let layout = dwrite_factory
            .CreateTextLayout(&wide_text, &text_format, 4096.0, 2048.0)
            .map_err(|e| format!("CreateTextLayout error: {e}"))?;

        let mut metrics = DWRITE_TEXT_METRICS::default();
        layout
            .GetMetrics(&mut metrics)
            .map_err(|e| format!("GetMetrics error: {e}"))?;

        let pad = (font_size * 0.18).ceil().max(4.0);
        let bmp_w = ((metrics.widthIncludingTrailingWhitespace.ceil() + pad * 2.0) as u32).clamp(8, 4096);
        let bmp_h = ((metrics.height.ceil() + pad * 2.0) as u32).clamp(8, 2048);

        let wic_bitmap = wic_factory
            .CreateBitmap(bmp_w, bmp_h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)
            .map_err(|e| format!("CreateBitmap error: {e}"))?;

        let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            ..Default::default()
        };

        let render_target = d2d_factory
            .CreateWicBitmapRenderTarget(&wic_bitmap, &rt_props)
            .map_err(|e| format!("CreateWicBitmapRenderTarget error: {e}"))?;

        let brush_color = D2D1_COLOR_F {
            r: color[0] as f32 / 255.0,
            g: color[1] as f32 / 255.0,
            b: color[2] as f32 / 255.0,
            a: color[3] as f32 / 255.0,
        };
        let brush = render_target
            .CreateSolidColorBrush(&brush_color, None)
            .map_err(|e| format!("CreateSolidColorBrush error: {e}"))?;

        render_target.BeginDraw();
        render_target.Clear(Some(&D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        }));
        render_target.DrawTextLayout(
            D2D_POINT_2F { x: pad, y: pad },
            &layout,
            &brush,
            D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
        );
        render_target
            .EndDraw(None, None)
            .map_err(|e| format!("EndDraw error: {e}"))?;

        let stride = bmp_w * 4;
        let mut pbgra = vec![0u8; (stride * bmp_h) as usize];
        let rc = WICRect {
            X: 0,
            Y: 0,
            Width: bmp_w as i32,
            Height: bmp_h as i32,
        };
        wic_bitmap
            .CopyPixels(&rc, stride, &mut pbgra)
            .map_err(|e| format!("CopyPixels error: {e}"))?;

        // Convert premultiplied BGRA to straight RGBA
        let mut rgba = Vec::with_capacity(pbgra.len());
        for px in pbgra.chunks_exact(4) {
            let a = px[3];
            if a == 0 {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
            } else if a == 255 {
                rgba.extend_from_slice(&[px[2], px[1], px[0], 255]);
            } else {
                let af = a as f32 / 255.0;
                let r = ((px[2] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                let g = ((px[1] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                let b = ((px[0] as f32 / af).round().clamp(0.0, 255.0)) as u8;
                rgba.extend_from_slice(&[r, g, b, a]);
            }
        }

        RgbaImage::from_raw(bmp_w, bmp_h, rgba)
            .ok_or_else(|| "Failed to build rendered text image".to_string())
    }
}

#[cfg(not(windows))]
pub fn render_text_bitmap(
    _text: &str,
    _font_size_px: f32,
    _color: [u8; 4],
    _is_emoji: bool,
) -> Result<RgbaImage, String> {
    Err("Text rendering requires Windows Direct2D".to_string())
}
