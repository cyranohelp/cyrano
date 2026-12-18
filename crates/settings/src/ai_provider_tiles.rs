use cyrano_configuration::AiProvider;
use eframe::egui::Ui;

use crate::text::AiProviderPageText;
use crate::widgets::{TileLook, choice_tiles};

/// The AI providers to choose from. Cyrano, as the AI provider, is not
/// offered until its service opens: only a configuration that chooses it,
/// which loads only in a build with the feature `development-server-urls`
/// while `CYRANO_API_BASE_URL` is set, shows it, as chosen.
const OFFERED_AI_PROVIDERS: [AiProvider; 2] = [AiProvider::OpenAi, AiProvider::Gemini];

const AI_PROVIDER_TILE_LOOK: TileLook = TileLook { bold: true, radio_button: true, centred: true };

/// The choice of the AI provider, as a tile for each, of the settings window
/// and the setup wizard.
pub(crate) fn ai_provider_tiles(
    ui: &mut Ui,
    ai_provider: &mut Option<AiProvider>,
    saved_ai_provider: Option<AiProvider>,
    ai_provider_text: &AiProviderPageText,
) {
    let ai_providers: Vec<AiProvider> = if saved_ai_provider == Some(AiProvider::Cyrano) {
        std::iter::once(AiProvider::Cyrano).chain(OFFERED_AI_PROVIDERS).collect()
    } else {
        OFFERED_AI_PROVIDERS.to_vec()
    };
    choice_tiles(
        ui,
        ai_provider,
        saved_ai_provider,
        &ai_providers,
        |ai_provider| match ai_provider {
            AiProvider::Cyrano => ai_provider_text.provider_cyrano.to_string(),
            AiProvider::OpenAi => ai_provider_text.provider_openai.to_string(),
            AiProvider::Gemini => ai_provider_text.provider_gemini.to_string(),
        },
        &AI_PROVIDER_TILE_LOOK,
    );
}
