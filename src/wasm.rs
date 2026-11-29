use crate::Card;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct RasterCard {
    card: Card,
    required: Vec<String>,
    assets: BTreeMap<String, Vec<u8>>,
}

#[wasm_bindgen]
impl RasterCard {
    #[wasm_bindgen(constructor)]
    pub fn new(kind: &str, data_json: &str) -> Result<RasterCard, JsError> {
        let kind = kind.parse().map_err(js_error)?;
        let card = Card::from_json(kind, data_json).map_err(js_error)?;
        let required = card.required_assets().map_err(js_error)?;
        Ok(Self {
            card,
            required,
            assets: BTreeMap::new(),
        })
    }

    #[wasm_bindgen(js_name = requiredAssets)]
    pub fn required_assets(&self) -> Vec<String> {
        self.required.clone()
    }

    #[wasm_bindgen(js_name = usesArtwork)]
    pub fn uses_artwork(&self) -> bool {
        self.card.uses_artwork()
    }

    #[wasm_bindgen(js_name = setAsset)]
    pub fn set_asset(&mut self, key: &str, bytes: Vec<u8>) -> Result<(), JsError> {
        if !self.required.iter().any(|required| required == key) {
            return Err(JsError::new(&format!("unexpected card asset: {key}")));
        }
        self.assets.insert(key.to_owned(), bytes);
        Ok(())
    }

    #[wasm_bindgen(js_name = renderPng)]
    pub fn render_png(&self, artwork: &[u8]) -> Result<Vec<u8>, JsError> {
        self.card
            .render_png(
                |key| {
                    self.assets
                        .get(key)
                        .ok_or_else(|| "asset bytes were not supplied".into())
                },
                (!artwork.is_empty()).then_some(artwork),
            )
            .map_err(js_error)
    }
}

fn js_error(message: String) -> JsError {
    JsError::new(&message)
}
