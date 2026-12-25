//! Offline `models.dev` snapshot covering all 42 providers with capability flags and preferences.

use crate::{BillingClass, BlobDigest, ModelCatalog, ZdrAssurance};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::{ContentDigest, PricingRateCardV1};

/// Static entry with context limit, output limit, capability flags, and token prices for one model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CatalogEntry {
    pub provider: &'static str,
    pub model_id: &'static str,
    pub context_window: u32,
    pub max_output_tokens: u32,
    pub input_micros_per_mtok: u64,
    pub output_micros_per_mtok: u64,
    pub supports_tools: bool,
    pub supports_vision: bool,
    pub supports_reasoning: bool,
}

/// Persistent user model picker preferences (`favorites` and `recents`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPreferences {
    pub favorites: Vec<String>,
    pub recents: Vec<String>,
}

impl ModelPreferences {
    /// Toggles a model in `favorites` and returns whether it is now favorited.
    pub fn toggle_favorite(&mut self, model_id: &str) -> bool {
        if let Some(idx) = self.favorites.iter().position(|m| m == model_id) {
            self.favorites.remove(idx);
            false
        } else {
            self.favorites.push(model_id.to_owned());
            true
        }
    }

    /// Moves `model_id` to the front of `recents` (capped at 20).
    pub fn record_recent(&mut self, model_id: &str) {
        self.recents.retain(|m| m != model_id);
        self.recents.insert(0, model_id.to_owned());
        self.recents.truncate(20);
    }
}

/// Default aggregator, billing, and `ZDR` metadata for one provider (`ADR-0014`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderProfile {
    pub provider: &'static str,
    pub is_aggregator: bool,
    pub default_billing: BillingClass,
    pub default_zdr: ZdrAssurance,
}

/// Offline list of 42 provider names (no outbound metadata requests).
pub const STATIC_PROVIDERS: &[&str] = &[
    "anthropic",
    "openai",
    "google",
    "google-vertex",
    "xai",
    "deepseek",
    "mistral",
    "qwen",
    "meta-llama",
    "amazon-bedrock",
    "azure-openai",
    "azure-ai-foundry",
    "cohere",
    "groq",
    "cerebras",
    "verda",
    "fireworks",
    "together",
    "openrouter",
    "perplexity",
    "nvidia-nim",
    "huggingface",
    "replicate",
    "deepinfra",
    "sambanova",
    "hyperbolic",
    "nebius",
    "chutes",
    "baseten",
    "novita",
    "moonshot",
    "zhipu",
    "minimax",
    "yi",
    "ollama",
    "llama-cpp",
    "mlx-lm",
    "lm-studio",
    "vllm",
    "opencode-zen",
    "opencode-go",
    "gateway",
];

#[allow(clippy::too_many_arguments)]
const fn m(
    provider: &'static str,
    model_id: &'static str,
    context_window: u32,
    max_output_tokens: u32,
    input_micros_per_mtok: u64,
    output_micros_per_mtok: u64,
    supports_tools: bool,
    supports_vision: bool,
    supports_reasoning: bool,
) -> CatalogEntry {
    CatalogEntry {
        provider,
        model_id,
        context_window,
        max_output_tokens,
        input_micros_per_mtok,
        output_micros_per_mtok,
        supports_tools,
        supports_vision,
        supports_reasoning,
    }
}

const STATIC_MODELS: &[CatalogEntry] = &[
    m(
        "anthropic",
        "claude-sonnet-4",
        200_000,
        64_000,
        3_000_000,
        15_000_000,
        true,
        true,
        true,
    ),
    m(
        "anthropic",
        "claude-opus-4",
        200_000,
        32_000,
        15_000_000,
        75_000_000,
        true,
        true,
        true,
    ),
    m(
        "openai", "gpt-5", 200_000, 64_000, 2_500_000, 10_000_000, true, true, true,
    ),
    m(
        "google",
        "gemini-2.5-pro",
        1_000_000,
        65_536,
        1_250_000,
        10_000_000,
        true,
        true,
        true,
    ),
    m(
        "google-vertex",
        "vertex/gemini-2.5-pro",
        1_000_000,
        65_536,
        1_250_000,
        10_000_000,
        true,
        true,
        true,
    ),
    m(
        "xai", "grok-3", 131_072, 32_768, 3_000_000, 15_000_000, true, true, true,
    ),
    m(
        "deepseek",
        "deepseek-r1",
        128_000,
        32_768,
        550_000,
        2_190_000,
        true,
        false,
        true,
    ),
    m(
        "mistral",
        "devstral-small",
        128_000,
        32_768,
        100_000,
        300_000,
        true,
        false,
        false,
    ),
    m(
        "qwen",
        "qwen3-coder-plus",
        262_144,
        65_536,
        1_000_000,
        5_000_000,
        true,
        false,
        true,
    ),
    m(
        "meta-llama",
        "llama-4-maverick",
        1_000_000,
        16_384,
        200_000,
        600_000,
        true,
        true,
        false,
    ),
    m(
        "amazon-bedrock",
        "bedrock/claude-sonnet-4",
        200_000,
        64_000,
        3_000_000,
        15_000_000,
        true,
        true,
        true,
    ),
    m(
        "azure-openai",
        "azure/gpt-5",
        200_000,
        64_000,
        2_500_000,
        10_000_000,
        true,
        true,
        true,
    ),
    m(
        "azure-ai-foundry",
        "foundry/gpt-4.1",
        128_000,
        32_768,
        2_000_000,
        8_000_000,
        true,
        true,
        false,
    ),
    m(
        "cohere",
        "command-a-03-2025",
        256_000,
        8_192,
        2_500_000,
        10_000_000,
        true,
        false,
        false,
    ),
    m(
        "groq",
        "groq/llama-3.3-70b-versatile",
        131_072,
        32_768,
        590_000,
        790_000,
        true,
        false,
        false,
    ),
    m(
        "cerebras",
        "qwen-3-32b",
        131_072,
        16_384,
        400_000,
        800_000,
        true,
        false,
        true,
    ),
    m(
        "verda",
        "qwen3-coder-30b-a3b",
        131_072,
        16_384,
        150_000,
        600_000,
        true,
        false,
        false,
    ),
    m(
        "fireworks",
        "fireworks/deepseek-r1",
        128_000,
        16_384,
        550_000,
        2_190_000,
        true,
        false,
        true,
    ),
    m(
        "together",
        "together/qwen3-235b",
        131_072,
        16_384,
        200_000,
        600_000,
        true,
        false,
        true,
    ),
    m(
        "openrouter",
        "openrouter/auto",
        200_000,
        32_768,
        0,
        0,
        true,
        true,
        true,
    ),
    m(
        "perplexity",
        "sonar-pro",
        200_000,
        8_192,
        3_000_000,
        15_000_000,
        false,
        false,
        false,
    ),
    m(
        "nvidia-nim",
        "nim/nemotron-ultra",
        128_000,
        16_384,
        0,
        0,
        true,
        false,
        true,
    ),
    m(
        "huggingface",
        "deepseek-ai/DeepSeek-V3",
        128_000,
        16_384,
        270_000,
        1_100_000,
        true,
        false,
        false,
    ),
    m(
        "replicate",
        "replicate/llama-4-scout",
        128_000,
        8_192,
        200_000,
        500_000,
        true,
        true,
        false,
    ),
    m(
        "deepinfra",
        "deepinfra/deepseek-v3",
        128_000,
        16_384,
        270_000,
        1_100_000,
        true,
        false,
        false,
    ),
    m(
        "sambanova",
        "sambanova/llama-3.3-70b",
        131_072,
        16_384,
        600_000,
        1_200_000,
        true,
        false,
        false,
    ),
    m(
        "hyperbolic",
        "hyperbolic/qwen2.5-coder-32b",
        32_768,
        8_192,
        200_000,
        200_000,
        true,
        false,
        false,
    ),
    m(
        "nebius",
        "nebius/deepseek-r1",
        128_000,
        16_384,
        800_000,
        2_400_000,
        true,
        false,
        true,
    ),
    m(
        "chutes",
        "chutes/deepseek-v3",
        128_000,
        16_384,
        200_000,
        800_000,
        true,
        false,
        false,
    ),
    m(
        "baseten",
        "baseten/deepseek-r1",
        128_000,
        16_384,
        700_000,
        2_200_000,
        true,
        false,
        true,
    ),
    m(
        "novita",
        "novita/deepseek-r1",
        128_000,
        16_384,
        700_000,
        2_500_000,
        true,
        false,
        true,
    ),
    m(
        "moonshot", "kimi-k2", 131_072, 16_384, 600_000, 2_500_000, true, true, true,
    ),
    m(
        "zhipu", "glm-4.5", 128_000, 16_384, 500_000, 2_000_000, true, true, true,
    ),
    m(
        "minimax",
        "minimax-m1",
        1_000_000,
        40_000,
        400_000,
        2_200_000,
        true,
        false,
        true,
    ),
    m(
        "yi",
        "yi-lightning",
        16_384,
        4_096,
        140_000,
        140_000,
        true,
        false,
        false,
    ),
    m(
        "ollama",
        "qwen2.5-coder:7b",
        32_768,
        8_192,
        0,
        0,
        true,
        false,
        false,
    ),
    m(
        "llama-cpp",
        "local-gguf",
        32_768,
        8_192,
        0,
        0,
        true,
        false,
        false,
    ),
    m(
        "mlx-lm",
        "local-mlx",
        32_768,
        8_192,
        0,
        0,
        true,
        false,
        false,
    ),
    m(
        "lm-studio",
        "local-lm-studio",
        32_768,
        8_192,
        0,
        0,
        true,
        false,
        false,
    ),
    m(
        "vllm",
        "local-vllm",
        65_536,
        16_384,
        0,
        0,
        true,
        false,
        false,
    ),
    m(
        "opencode-zen",
        "opencode-zen/claude-sonnet-4",
        200_000,
        64_000,
        3_000_000,
        15_000_000,
        true,
        true,
        true,
    ),
    m(
        "opencode-go",
        "opencode-go/qwen3-coder",
        131_072,
        16_384,
        0,
        0,
        true,
        false,
        false,
    ),
    m(
        "gateway",
        "gateway/qwen3-coder",
        131_072,
        16_384,
        0,
        0,
        true,
        false,
        false,
    ),
];

/// Returns `true` when `model_id` contains a dynamic aggregator suffix (`:fastest`, `:cheapest`, `:auto`).
pub fn has_dynamic_aggregator_suffix(model_id: &str) -> bool {
    let Some((_, suffix)) = model_id.rsplit_once(':') else {
        return false;
    };
    suffix.eq_ignore_ascii_case("fastest")
        || suffix.eq_ignore_ascii_case("cheapest")
        || suffix.eq_ignore_ascii_case("auto")
}

/// Offline catalog that reads [`STATIC_PROVIDERS`] and [`STATIC_MODELS`].
#[derive(Clone, Copy, Debug, Default)]
pub struct StaticModelCatalog;

impl StaticModelCatalog {
    /// Creates the default catalog snapshot.
    pub fn new() -> Self {
        Self
    }

    /// Returns the list of all bundled provider identifiers.
    pub fn providers(&self) -> &'static [&'static str] {
        STATIC_PROVIDERS
    }

    /// Returns the list of bundled model entries.
    pub fn models(&self) -> &'static [CatalogEntry] {
        STATIC_MODELS
    }

    /// Returns the provider identifier for a bundled `model_id`.
    pub fn provider_for_model(&self, model_id: &str) -> Option<&'static str> {
        STATIC_MODELS
            .iter()
            .find(|m| m.model_id == model_id)
            .map(|m| m.provider)
    }

    /// Returns the provider profile metadata (aggregator, billing class, and `ZDR` tier).
    pub fn provider_profile(&self, provider: &str) -> Option<ProviderProfile> {
        let profile = match provider {
            "huggingface" => ProviderProfile {
                provider: "huggingface",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::SelfReportedAggregator,
            },
            "openrouter" => ProviderProfile {
                provider: "openrouter",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::SelfReportedAggregator,
            },
            "opencode-zen" => ProviderProfile {
                provider: "opencode-zen",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::SelfReportedAggregator,
            },
            "opencode-go" => ProviderProfile {
                provider: "opencode-go",
                is_aggregator: true,
                default_billing: BillingClass::QuotaPack,
                default_zdr: ZdrAssurance::Unverified,
            },
            "gateway" => ProviderProfile {
                provider: "gateway",
                is_aggregator: true,
                default_billing: BillingClass::MeteredPayg,
                default_zdr: ZdrAssurance::ContractualDpaPinned,
            },
            "ollama" | "llama-cpp" | "mlx-lm" | "lm-studio" | "vllm" => {
                if let Some(&name) = STATIC_PROVIDERS.iter().find(|&&p| p == provider) {
                    ProviderProfile {
                        provider: name,
                        is_aggregator: false,
                        default_billing: BillingClass::LocalFree,
                        default_zdr: ZdrAssurance::ContractualDpaPinned,
                    }
                } else {
                    return None;
                }
            }
            other => {
                let &name = STATIC_PROVIDERS.iter().find(|&&p| p == other)?;
                ProviderProfile {
                    provider: name,
                    is_aggregator: false,
                    default_billing: BillingClass::ByokDirect,
                    default_zdr: ZdrAssurance::ContractualDpaPinned,
                }
            }
        };
        Some(profile)
    }

    /// Returns the canonical model family for cross-host `Verify` exclusion.
    ///
    /// Strips any leading `<org>/` namespace segment and trailing `:<tag_or_provider>` suffix.
    pub fn family_for_model(&self, model_id: &str) -> Option<&'static str> {
        let trimmed = model_id.trim();
        let after_org = trimmed
            .rsplit_once('/')
            .map(|(_, name)| name)
            .unwrap_or(trimmed);
        let base = after_org
            .split_once(':')
            .map(|(name, _)| name)
            .unwrap_or(after_org)
            .to_ascii_lowercase();

        if base.starts_with("claude") {
            Some("claude")
        } else if base.starts_with("gpt")
            || base.starts_with("o1")
            || base.starts_with("o3")
            || base.starts_with("o4")
        {
            Some("gpt")
        } else if base.starts_with("gemini") {
            Some("gemini")
        } else if base.starts_with("grok") {
            Some("grok")
        } else if base.starts_with("deepseek") {
            Some("deepseek")
        } else if base.starts_with("mistral")
            || base.starts_with("devstral")
            || base.starts_with("codestral")
        {
            Some("mistral")
        } else if base.starts_with("qwen") {
            Some("qwen")
        } else if base.starts_with("glm") {
            Some("glm")
        } else if base.starts_with("kimi") || base.starts_with("moonshot") {
            Some("kimi")
        } else if base.starts_with("minimax") {
            Some("minimax")
        } else if base.starts_with("llama") || base == "local-gguf" {
            Some("llama")
        } else if base == "local-mlx" {
            Some("mlx")
        } else {
            None
        }
    }
}

impl ModelCatalog for StaticModelCatalog {
    fn context_window(&self, model_id: &str) -> Option<u32> {
        STATIC_MODELS
            .iter()
            .find(|m| m.model_id == model_id)
            .map(|m| m.context_window)
    }

    fn price_micros_per_mtok(&self, model_id: &str) -> Option<(u64, u64)> {
        STATIC_MODELS
            .iter()
            .find(|m| m.model_id == model_id)
            .map(|m| (m.input_micros_per_mtok, m.output_micros_per_mtok))
    }

    fn provider_count(&self) -> usize {
        STATIC_PROVIDERS.len()
    }

    fn catalog_digest(&self) -> BlobDigest {
        let mut hasher = Sha256::new();
        for p in STATIC_PROVIDERS {
            hasher.update(p.as_bytes());
            hasher.update(b"\n");
        }
        for m in STATIC_MODELS {
            hasher.update(m.provider.as_bytes());
            hasher.update(b":");
            hasher.update(m.model_id.as_bytes());
            hasher.update(b":");
            hasher.update(m.context_window.to_le_bytes());
            hasher.update(m.input_micros_per_mtok.to_le_bytes());
            hasher.update(m.output_micros_per_mtok.to_le_bytes());
        }
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        BlobDigest(ContentDigest(out))
    }
}

/// Model catalog decorator applying signed customer [`PricingRateCardV1`] overrides (`0%` markup).
#[derive(Clone, Debug)]
pub struct OverrideModelCatalog<B: ModelCatalog> {
    base: B,
    rate_card: PricingRateCardV1,
    pricing_rev_sha256: [u8; 32],
}

fn compute_pricing_rev_sha256(card: &PricingRateCardV1) -> [u8; 32] {
    let digest = Sha256::digest(srx_policy::pricing_rate_card_v1_signing_bytes(card));
    let mut sha = [0u8; 32];
    sha.copy_from_slice(&digest);
    sha
}

impl<B: ModelCatalog> OverrideModelCatalog<B> {
    /// Wraps `base` with a caller-verified [`PricingRateCardV1`] override table.
    pub fn new(base: B, rate_card: PricingRateCardV1) -> Result<Self, crate::LlmError> {
        srx_policy::validate_pricing_rate_card_v1_fields(&rate_card).map_err(|e| {
            crate::LlmError::SpendLeaseStoreFailed {
                detail: format!("invalid PricingRateCardV1: {e}"),
            }
        })?;
        let pricing_rev_sha256 = compute_pricing_rev_sha256(&rate_card);
        Ok(Self {
            base,
            rate_card,
            pricing_rev_sha256,
        })
    }

    /// Verifies a signed [`PricingRateCardV1`] against `root` at `now_ns` before wrapping `base`.
    pub fn from_verified(
        base: B,
        rate_card: PricingRateCardV1,
        root: &srx_policy::OrgQuorumTrustRoot,
        min_revision_epoch: u64,
        now_ns: i64,
    ) -> Result<Self, crate::LlmError> {
        srx_policy::verify_pricing_rate_card_v1(&rate_card, root, min_revision_epoch, now_ns)
            .map_err(|e| crate::LlmError::SpendLeaseStoreFailed {
                detail: format!("PricingRateCardV1 verification failed: {e}"),
            })?;
        Self::new(base, rate_card)
    }

    /// Returns `true` when `now_ns` lies within this rate card's validity window (with clock-skew grace).
    pub fn is_active_at(&self, now_ns: i64) -> bool {
        now_ns > 0
            && now_ns <= self.rate_card.expires_ns
            && now_ns
                >= self
                    .rate_card
                    .issued_ns
                    .saturating_sub(srx_policy::SPEND_LEASE_CLOCK_SKEW_NS)
    }

    /// Returns the lowercase 64-hex `pricing_rev` digest matching `FinOpsExtV1.pricing_rev`.
    pub fn pricing_rev_sha256_hex(&self) -> String {
        crate::lease::hex_lower_bytes(&self.pricing_rev_sha256)
    }

    /// Returns the underlying [`PricingRateCardV1`].
    pub fn rate_card(&self) -> &PricingRateCardV1 {
        &self.rate_card
    }

    /// Returns the wrapped base catalog.
    pub fn base(&self) -> &B {
        &self.base
    }
}

impl<B: ModelCatalog> ModelCatalog for OverrideModelCatalog<B> {
    fn context_window(&self, model_id: &str) -> Option<u32> {
        self.base.context_window(model_id)
    }

    fn price_micros_per_mtok(&self, model_id: &str) -> Option<(u64, u64)> {
        if let Some(ov) = self.rate_card.overrides.get(model_id) {
            return Some((ov.input_micro_usd_per_mtok, ov.output_micro_usd_per_mtok));
        }
        self.base.price_micros_per_mtok(model_id)
    }

    fn provider_count(&self) -> usize {
        self.base.provider_count()
    }

    fn catalog_digest(&self) -> BlobDigest {
        let mut hasher = Sha256::new();
        hasher.update(self.base.catalog_digest().0.0);
        hasher.update(self.pricing_rev_sha256);
        let digest = hasher.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        BlobDigest(ContentDigest(out))
    }
}

#[cfg(test)]
mod override_catalog_tests {
    use super::*;
    use crate::lease::estimate_max_request_cost_micros;
    use ed25519_dalek::SigningKey;
    use srx_proto::{ModelPriceOverride, OrgKeySig, PRICING_RATE_CARD_V1_SCHEMA_VER};
    use std::collections::BTreeMap;

    fn sample_card(zero_byok_markup: bool, input_price: u64) -> PricingRateCardV1 {
        let mut overrides = BTreeMap::new();
        overrides.insert(
            "gpt-5".to_owned(),
            ModelPriceOverride {
                input_micro_usd_per_mtok: input_price,
                output_micro_usd_per_mtok: 2_000_000,
            },
        );
        overrides.insert(
            "enterprise-private-v1".to_owned(),
            ModelPriceOverride {
                input_micro_usd_per_mtok: 4_000_000,
                output_micro_usd_per_mtok: 8_000_000,
            },
        );
        PricingRateCardV1 {
            schema_ver: PRICING_RATE_CARD_V1_SCHEMA_VER,
            org_scope: "acme".to_owned(),
            signer_set_epoch: 1,
            revision_epoch: 3,
            issued_ns: 1_000,
            expires_ns: 5_000,
            zero_byok_markup,
            overrides,
            signature: OrgKeySig {
                key_id: "k1".to_owned(),
                signature_hex: "00".repeat(64),
            },
        }
    }

    #[test]
    fn override_catalog_supersedes_prices_unlocks_custom_model_and_updates_digest()
    -> Result<(), crate::LlmError> {
        let c1 =
            OverrideModelCatalog::new(StaticModelCatalog::new(), sample_card(true, 1_000_000))?;
        let c2 =
            OverrideModelCatalog::new(StaticModelCatalog::new(), sample_card(true, 2_000_000))?;

        assert_eq!(
            c1.price_micros_per_mtok("gpt-5"),
            Some((1_000_000, 2_000_000))
        );
        assert_eq!(
            c1.price_micros_per_mtok("enterprise-private-v1"),
            Some((4_000_000, 8_000_000))
        );
        assert_eq!(c1.pricing_rev_sha256_hex().len(), 64);
        assert_ne!(c1.pricing_rev_sha256_hex(), c2.pricing_rev_sha256_hex());
        assert_ne!(c1.catalog_digest(), c2.catalog_digest());

        let est =
            estimate_max_request_cost_micros(&c1, "openai", "enterprise-private-v1", 40, 100)?;
        assert_eq!(est, 40 + 800);

        assert!(
            OverrideModelCatalog::new(StaticModelCatalog::new(), sample_card(false, 1)).is_err()
        );
        let mut empty = sample_card(true, 1);
        empty.overrides.clear();
        assert!(OverrideModelCatalog::new(StaticModelCatalog::new(), empty).is_err());
        Ok(())
    }

    #[test]
    fn override_catalog_enforces_ttl_and_safe_identifiers() {
        let mut long_ttl = sample_card(true, 1_000_000);
        long_ttl.expires_ns = long_ttl.issued_ns + srx_policy::MAX_PRICING_RATE_CARD_TTL_NS + 1;
        assert!(OverrideModelCatalog::new(StaticModelCatalog::new(), long_ttl).is_err());

        for bad_scope in [
            "",
            " acme",
            "acme ",
            "acme corp",
            "ac\u{202E}me",
            "ac\x00me",
        ] {
            let mut card = sample_card(true, 1_000_000);
            card.org_scope = bad_scope.to_owned();
            assert!(
                OverrideModelCatalog::new(StaticModelCatalog::new(), card).is_err(),
                "expected invalid org_scope '{bad_scope:?}' to fail"
            );
        }

        for bad_model in ["", " gpt-5", "gpt-5 ", "gpt 5", "gpt\u{202E}5", "gpt\x075"] {
            let mut card = sample_card(true, 1_000_000);
            card.overrides.insert(
                bad_model.to_owned(),
                ModelPriceOverride {
                    input_micro_usd_per_mtok: 1,
                    output_micro_usd_per_mtok: 2,
                },
            );
            assert!(
                OverrideModelCatalog::new(StaticModelCatalog::new(), card).is_err(),
                "expected invalid model_id '{bad_model:?}' to fail"
            );
        }

        let high_in = sample_card(true, srx_policy::MAX_PRICING_RATE_MICRO_USD_PER_MTOK + 1);
        assert!(OverrideModelCatalog::new(StaticModelCatalog::new(), high_in).is_err());

        let mut high_out = sample_card(true, 1_000_000);
        if let Some(entry) = high_out.overrides.get_mut("gpt-5") {
            entry.output_micro_usd_per_mtok = srx_policy::MAX_PRICING_RATE_MICRO_USD_PER_MTOK + 1;
        }
        assert!(OverrideModelCatalog::new(StaticModelCatalog::new(), high_out).is_err());
    }

    #[test]
    fn override_catalog_from_verified_enforces_signature_rollback_expiry_and_digest_parity()
    -> Result<(), crate::LlmError> {
        let key = SigningKey::from_bytes(&[7u8; 32]);
        let mut keys = BTreeMap::new();
        keys.insert("k1".to_owned(), key.verifying_key().to_bytes());
        let root = srx_policy::OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        };

        let issued_ns = 1_700_000_000_000_000_000i64;
        let expires_ns = issued_ns + 3_600_000_000_000i64;
        let mut card = sample_card(true, 1_500_000);
        card.issued_ns = issued_ns;
        card.expires_ns = expires_ns;
        card.signature = srx_policy::sign_pricing_rate_card_v1(&card, "k1", &key);

        let catalog = OverrideModelCatalog::from_verified(
            StaticModelCatalog::new(),
            card.clone(),
            &root,
            card.revision_epoch,
            issued_ns + 1_000,
        )?;
        assert_eq!(
            catalog.pricing_rev_sha256_hex(),
            srx_policy::pricing_rate_card_v1_sha256_hex(&card)
        );
        assert!(catalog.is_active_at(issued_ns - srx_policy::SPEND_LEASE_CLOCK_SKEW_NS));
        assert!(catalog.is_active_at(expires_ns));
        assert!(!catalog.is_active_at(expires_ns + 1));
        assert!(!catalog.is_active_at(0));

        // Tampered price fails signature verification.
        let mut tampered = card.clone();
        if let Some(entry) = tampered.overrides.get_mut("gpt-5") {
            entry.input_micro_usd_per_mtok += 1;
        }
        assert!(
            OverrideModelCatalog::from_verified(
                StaticModelCatalog::new(),
                tampered,
                &root,
                card.revision_epoch,
                issued_ns + 1_000,
            )
            .is_err()
        );

        // Revision rollback rejected.
        assert!(
            OverrideModelCatalog::from_verified(
                StaticModelCatalog::new(),
                card.clone(),
                &root,
                card.revision_epoch + 1,
                issued_ns + 1_000,
            )
            .is_err()
        );

        // Expired now_ns rejected.
        assert!(
            OverrideModelCatalog::from_verified(
                StaticModelCatalog::new(),
                card.clone(),
                &root,
                card.revision_epoch,
                expires_ns + 1,
            )
            .is_err()
        );

        // Future-dated card outside clock-skew grace rejected.
        assert!(
            OverrideModelCatalog::from_verified(
                StaticModelCatalog::new(),
                card,
                &root,
                3,
                issued_ns - srx_policy::SPEND_LEASE_CLOCK_SKEW_NS - 1,
            )
            .is_err()
        );
        Ok(())
    }
}
