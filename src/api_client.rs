use crate::error::{CliError, CliResult};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const BASE_URL: &str = "https://orbitflare.com/api/customer/v2";
/// User agent sent on every API request.
pub const USER_AGENT: &str = concat!("orbitflare-cli/", env!("CARGO_PKG_VERSION"));
const PUBLIC_RPC_PLANS_URL: &str = "https://orbitflare.com/api/products/category/rpc-plans";

#[derive(Deserialize)]
struct ApiResponse<T> {
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub data: Option<T>,
    #[serde(default)]
    pub error: Option<String>,
}

#[derive(Deserialize, Debug, Default)]
pub struct DeviceCodeData {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

#[derive(Deserialize, Debug, Default)]
pub struct DeviceTokenData {
    pub access_token: String,
    #[serde(default)]
    pub user: Option<UserData>,
}

#[derive(Deserialize, Debug, Default)]
pub struct WalletChallengeData {
    pub challenge: String,
    #[serde(default)]
    pub challenge_id: Option<String>,
}

#[derive(Deserialize, Debug, Default)]
pub struct WalletAuthData {
    pub access_token: String,
    #[serde(default)]
    pub user: Option<UserData>,
    #[serde(default)]
    pub api_key: Option<ApiKeyData>,
}

#[derive(Deserialize, Debug)]
pub struct ApiKeyData {
    #[serde(default)]
    pub key: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct UserData {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub wallet_address: Option<String>,
    #[serde(default)]
    pub payment_wallet_address: Option<String>,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ProfileData {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub wallet_address: Option<String>,
    #[serde(default)]
    pub payment_wallet_address: Option<String>,
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default)]
    pub connected_accounts: Option<ConnectedAccounts>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ConnectedAccounts {
    #[serde(default)]
    pub discord: Option<bool>,
    #[serde(default)]
    pub github: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct ApiKeyEntry {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub key_masked: Option<String>,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub ip_whitelist: Vec<String>,
    #[serde(default)]
    pub ip_count: Option<u32>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct ApiKeysWrapper {
    #[serde(default)]
    pub api_keys: Vec<ApiKeyEntry>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct LicensesWrapper {
    #[serde(default)]
    pub licenses: Vec<LicenseData>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LicenseData {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub license_key: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub issued_date: Option<String>,
    #[serde(default)]
    pub renewal_date: Option<String>,
    #[serde(default)]
    pub auth_mode: Option<String>,
    #[serde(default)]
    pub allowed_locations: Vec<LocationData>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LocationData {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub urls: Option<LocationUrls>,
    #[serde(default)]
    pub slots: Option<u32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LocationUrls {
    #[serde(default)]
    pub rpc: Option<String>,
    #[serde(default)]
    pub websocket: Option<String>,
    #[serde(default)]
    pub yellowstone: Option<String>,
    #[serde(default)]
    pub jetstream: Option<String>,
    #[serde(default)]
    pub tx_sender: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct LicenseDetailWrapper {
    #[serde(default)]
    pub license: Option<LicenseDetailData>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct LicenseDetailData {
    #[serde(default)]
    pub license_key: Option<String>,
    #[serde(default)]
    pub issued_date: Option<String>,
    #[serde(default)]
    pub renewal_date: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub auth_mode: Option<String>,
    #[serde(default)]
    pub auto_renew_enabled: Option<bool>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub allowed_locations: Vec<LocationData>,
    #[serde(default)]
    pub allowed_domains: Vec<String>,
    #[serde(default)]
    pub devnet_allowed_domains: Vec<String>,
    #[serde(default)]
    pub whitelisted_ips: std::collections::HashMap<String, Vec<WhitelistedIp>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WhitelistedIp {
    #[serde(default)]
    pub ip_address: Option<String>,
    #[serde(default)]
    pub is_rented: Option<bool>,
    #[serde(default)]
    pub expires_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct InvoiceData {
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default, rename = "type")]
    pub invoice_type: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub billing_subtotal: Option<f64>,
    #[serde(default)]
    pub billing_tax: Option<f64>,
    #[serde(default)]
    pub billing_total: Option<f64>,
    #[serde(default)]
    pub billing_balance: Option<f64>,
    #[serde(default)]
    pub due_date: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub licenses: Vec<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discount_amount: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub payments: Vec<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PaginatedInvoices {
    #[serde(default)]
    pub data: Vec<InvoiceData>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct BalanceData {
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TopupPrepareData {
    #[serde(default)]
    pub transaction: Option<String>,
    #[serde(default)]
    pub memo: Option<String>,
    #[serde(default)]
    pub amount_usdc: Option<f64>,
    #[serde(default)]
    pub amount_micro_usdc: Option<u64>,
    #[serde(default)]
    pub destination_wallet: Option<String>,
    #[serde(default)]
    pub blockhash: Option<String>,
    #[serde(default)]
    pub last_valid_block_height: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TopupConfirmData {
    #[serde(default)]
    pub balance: Option<f64>,
    #[serde(default)]
    pub amount_credited: Option<f64>,
    #[serde(default)]
    pub invoice_reference: Option<String>,
    #[serde(default)]
    pub transaction_signature: Option<String>,
    /// "pending" when the transaction was already submitted and is still confirming.
    #[serde(default)]
    pub confirmation: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TopupHistoryData {
    #[serde(default)]
    pub transactions: Option<PaginatedTopupTransactions>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PaginatedTopupTransactions {
    #[serde(default)]
    pub data: Vec<TopupTransaction>,
    #[serde(default)]
    pub current_page: Option<u64>,
    #[serde(default)]
    pub last_page: Option<u64>,
    #[serde(default)]
    pub per_page: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct TopupTransaction {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default, rename = "type")]
    pub tx_type: Option<String>,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub balance_before: Option<f64>,
    #[serde(default)]
    pub balance_after: Option<f64>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub gateway: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct RpcPlansWrapper {
    #[serde(default)]
    pub plans: Vec<RpcPlan>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct RpcPlan {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default, rename = "type")]
    pub plan_type: Option<String>,
    #[serde(default)]
    pub price_type: Option<String>,
    #[serde(default)]
    pub pricing: Option<serde_json::Value>,
    #[serde(default)]
    pub base_price: Option<serde_json::Value>,
    #[serde(default)]
    pub limits: Option<serde_json::Value>,
    /// Regions the plan is sold in; send a `value` as the order's `location`.
    #[serde(default)]
    pub locations: Vec<PlanLocation>,
    /// True when the plan is sold in more than one region and an order must name one.
    #[serde(default)]
    pub location_required: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PlanLocation {
    pub value: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub country_code: Option<String>,
    #[serde(default = "default_true")]
    pub in_stock: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize, Default)]
struct PublicCatalog {
    #[serde(default)]
    products: Vec<RpcPlan>,
}

pub async fn public_rpc_plans() -> CliResult<Vec<RpcPlan>> {
    let resp = Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()?
        .get(PUBLIC_RPC_PLANS_URL)
        .send()
        .await?;
    let status = resp.status();
    let text = resp.text().await?;
    if !status.is_success() {
        return Err(format!(
            "GET {} — HTTP {}: {}",
            PUBLIC_RPC_PLANS_URL,
            status.as_u16(),
            extract_error(&text)
        )
        .into());
    }
    let parsed: serde_json::Value = serde_json::from_str(&text)?;
    let catalog: PublicCatalog = serde_json::from_value(parsed["data"].clone()).unwrap_or_default();
    Ok(catalog.products)
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderValidateData {
    #[serde(default)]
    pub product: Option<serde_json::Value>,
    #[serde(default)]
    pub billing_period: Option<String>,
    #[serde(default)]
    pub pricing: Option<OrderPricing>,
    #[serde(default)]
    pub discount: Option<serde_json::Value>,
    #[serde(default)]
    pub user_balance: Option<serde_json::Value>,
    #[serde(default)]
    pub can_afford: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderPricing {
    #[serde(default)]
    pub base_price: Option<serde_json::Value>,
    #[serde(default)]
    pub period_months: Option<serde_json::Value>,
    #[serde(default)]
    pub period_total: Option<serde_json::Value>,
    #[serde(default)]
    pub discount_percent: Option<serde_json::Value>,
    #[serde(default)]
    pub discount_amount: Option<serde_json::Value>,
    #[serde(default)]
    pub final_price: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderPurchaseData {
    #[serde(default)]
    pub order: Option<OrderPurchaseInfo>,
    #[serde(default)]
    pub license: Option<OrderLicense>,
    #[serde(default)]
    pub invoice: Option<OrderInvoiceRef>,
    #[serde(default)]
    pub new_balance: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderPurchaseInfo {
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub total_amount: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderLicense {
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub renewal_date: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderInvoiceRef {
    #[serde(default)]
    pub reference: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrdersListData {
    #[serde(default)]
    pub orders: Option<PaginatedOrders>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PaginatedOrders {
    #[serde(default)]
    pub data: Vec<OrderListItem>,
    #[serde(default)]
    pub current_page: Option<u64>,
    #[serde(default)]
    pub last_page: Option<u64>,
    #[serde(default)]
    pub per_page: Option<u64>,
    #[serde(default)]
    pub total: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderListItem {
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub payment_status: Option<String>,
    #[serde(default)]
    pub product_name: Option<String>,
    #[serde(default)]
    pub product_slug: Option<String>,
    #[serde(default)]
    pub total_amount: Option<f64>,
    #[serde(default)]
    pub billing_period: Option<String>,
    #[serde(default)]
    pub placed_at: Option<String>,
    #[serde(default)]
    pub fulfilled_at: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderDetailData {
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub payment_status: Option<String>,
    #[serde(default)]
    pub payment_method: Option<String>,
    #[serde(default)]
    pub product: Option<serde_json::Value>,
    #[serde(default)]
    pub billing_period: Option<String>,
    #[serde(default)]
    pub total_amount: Option<f64>,
    #[serde(default)]
    pub pricing_breakdown: Option<serde_json::Value>,
    #[serde(default)]
    pub placed_at: Option<String>,
    #[serde(default)]
    pub paid_at: Option<String>,
    #[serde(default)]
    pub fulfilled_at: Option<String>,
    #[serde(default)]
    pub invoice: Option<OrderInvoiceDetail>,
    #[serde(default)]
    pub license: Option<OrderLicense>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct OrderInvoiceDetail {
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub billing_total: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct PayInvoiceData {
    #[serde(default)]
    pub balance_used: Option<f64>,
    #[serde(default)]
    pub remainder: Option<f64>,
    #[serde(default)]
    pub invoice_status: Option<String>,
    #[serde(default)]
    pub new_user_balance: Option<f64>,
}

pub enum DevicePollResult {
    Success(DeviceTokenData),
    Pending,
    SlowDown,
    Expired,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CreatedApiKey {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub key_masked: Option<String>,
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub ip_whitelist: Vec<String>,
    #[serde(default)]
    pub ip_count: Option<u32>,
    #[serde(default)]
    pub created_at: Option<String>,
}

fn unwrap_field<T: serde::de::DeserializeOwned>(
    value: serde_json::Value,
    key: &str,
) -> CliResult<T> {
    let inner = match value.get(key) {
        Some(v) if v.is_object() => v.clone(),
        _ => value,
    };
    Ok(serde_json::from_value(inner)?)
}

fn extract_error(body: &str) -> String {
    let trimmed = body.trim();
    if let Ok(parsed) = serde_json::from_str::<ApiResponse<serde_json::Value>>(trimmed) {
        if let Some(msg) = parsed.message {
            return msg;
        }
        if let Some(err) = parsed.error {
            return err;
        }
    }
    if trimmed.starts_with('<') || trimmed.starts_with("<!") {
        return "Server Error".to_string();
    }
    trimmed.to_string()
}

type ApiResult<T> = CliResult<T>;

pub struct OrbitApi {
    client: Client,
    api_key: Option<String>,
    token: Option<String>,
}

impl OrbitApi {
    pub fn new() -> Self {
        Self::with_api_key(None)
    }

    pub fn with_api_key(api_key: Option<String>) -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");
        Self {
            client,
            api_key,
            token: None,
        }
    }

    pub fn with_token(token: &str) -> Self {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");
        Self {
            client,
            api_key: None,
            token: Some(token.to_string()),
        }
    }

    fn auth_header(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(ref key) = self.api_key {
            req.header("X-ORBIT-KEY", key)
        } else if let Some(ref tok) = self.token {
            req.header("Authorization", format!("Bearer {}", tok))
        } else {
            req
        }
    }

    pub async fn device_code(&self) -> CliResult<DeviceCodeData> {
        let req = self.client.post(format!("{}/auth/device/code", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "POST /auth/device/code — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<DeviceCodeData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn device_token(&self, device_code: &str) -> CliResult<DevicePollResult> {
        let req = self
            .client
            .post(format!("{}/auth/device/token", BASE_URL))
            .json(&serde_json::json!({ "device_code": device_code }));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;

        if status.is_success() {
            let parsed: ApiResponse<DeviceTokenData> = serde_json::from_str(&text)?;
            if let Some(data) = parsed.data {
                return Ok(DevicePollResult::Success(data));
            }
        }

        if let Ok(parsed) = serde_json::from_str::<ApiResponse<serde_json::Value>>(&text) {
            match parsed.error.as_deref() {
                Some("authorization_pending") => return Ok(DevicePollResult::Pending),
                Some("slow_down") => return Ok(DevicePollResult::SlowDown),
                Some("expired_token") => return Ok(DevicePollResult::Expired),
                _ => {}
            }
        }

        if status.as_u16() == 428 {
            return Ok(DevicePollResult::Pending);
        }
        if status.as_u16() == 429 {
            return Ok(DevicePollResult::SlowDown);
        }
        if status.as_u16() == 410 {
            return Ok(DevicePollResult::Expired);
        }

        Err(format!(
            "POST /auth/device/token — HTTP {}: {}",
            status.as_u16(),
            extract_error(&text)
        )
        .into())
    }

    pub async fn wallet_challenge(&self, wallet_address: &str) -> CliResult<WalletChallengeData> {
        let req = self
            .client
            .post(format!("{}/auth/wallet/challenge", BASE_URL))
            .json(&serde_json::json!({ "wallet_address": wallet_address }));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "POST /auth/wallet/challenge — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<WalletChallengeData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn wallet_verify(
        &self,
        wallet_address: &str,
        signature: &str,
        challenge_id: Option<&str>,
        code: Option<&str>,
    ) -> CliResult<WalletAuthData> {
        let mut body =
            serde_json::json!({ "wallet_address": wallet_address, "signature": signature });
        if let Some(id) = challenge_id {
            body["challenge_id"] = serde_json::json!(id);
        }
        if let Some(code) = code {
            body["code"] = serde_json::json!(code);
        }
        let req = self
            .client
            .post(format!("{}/auth/wallet/verify", BASE_URL))
            .json(&body);
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            if status.as_u16() == 404 {
                return Err(CliError::WalletNotLinked);
            }
            if let Ok(parsed) = serde_json::from_str::<ApiResponse<serde_json::Value>>(&text) {
                match parsed.error.as_deref() {
                    Some("wallet_not_linked") => return Err(CliError::WalletNotLinked),
                    Some("two_factor_required") => return Err(CliError::TwoFactorRequired),
                    _ => {}
                }
            }
            return Err(format!(
                "POST /auth/wallet/verify — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<WalletAuthData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn wallet_register(
        &self,
        wallet_address: &str,
        signature: &str,
        name: &str,
        email: &str,
        challenge_id: Option<&str>,
    ) -> CliResult<WalletAuthData> {
        let mut body = serde_json::json!({ "wallet_address": wallet_address, "signature": signature, "name": name, "email": email });
        if let Some(id) = challenge_id {
            body["challenge_id"] = serde_json::json!(id);
        }
        let req = self
            .client
            .post(format!("{}/auth/wallet/register", BASE_URL))
            .json(&body);
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let retry_after = resp
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok());
        let text = resp.text().await?;
        if status.as_u16() == 429 {
            let wait = retry_after
                .map(|s| format!(" Try again in {} minute(s).", s.div_ceil(60).max(1)))
                .unwrap_or_default();
            return Err(format!("{}{}", extract_error(&text), wait).into());
        }
        if !status.is_success() {
            return Err(format!(
                "POST /auth/wallet/register — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<WalletAuthData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn me_with_api_key(&self, api_key: &str) -> CliResult<UserData> {
        let resp = self
            .client
            .get(format!("{}/auth/me", BASE_URL))
            .header("X-ORBIT-KEY", api_key)
            .send()
            .await?;
        self.parse_user_response(resp).await
    }

    pub async fn me_with_token(&self, token: &str) -> CliResult<UserData> {
        let req = self
            .client
            .get(format!("{}/auth/me", BASE_URL))
            .header("Authorization", format!("Bearer {}", token));
        let resp = self.auth_header(req).send().await?;
        self.parse_user_response(resp).await
    }

    async fn parse_user_response(&self, resp: reqwest::Response) -> CliResult<UserData> {
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "GET /auth/me — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<UserData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn profile(&self) -> CliResult<ProfileData> {
        let req = self.client.get(format!("{}/profile", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let data: serde_json::Value = self.parse_response(resp, "GET /profile").await?;
        unwrap_field(data, "profile")
    }

    pub async fn logout(&self) -> CliResult<()> {
        let req = self.client.post(format!("{}/auth/logout", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(resp, "POST /auth/logout").await?;
        Ok(())
    }

    pub async fn balance(&self) -> CliResult<BalanceData> {
        let req = self.client.get(format!("{}/balance", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "GET /balance — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<BalanceData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn licenses(&self) -> CliResult<Vec<LicenseData>> {
        let req = self.client.get(format!("{}/licenses", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "GET /licenses — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<LicensesWrapper> = serde_json::from_str(&text)?;
        Ok(parsed.data.map(|w| w.licenses).unwrap_or_default())
    }

    pub async fn license_detail(&self, license_key: &str) -> CliResult<Option<LicenseDetailData>> {
        let req = self
            .client
            .get(format!("{}/licenses/{}", BASE_URL, license_key));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "GET /licenses/{} — HTTP {}: {}",
                license_key,
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<LicenseDetailWrapper> = serde_json::from_str(&text)?;
        Ok(parsed.data.and_then(|w| w.license))
    }

    pub async fn invoices(&self) -> CliResult<Vec<InvoiceData>> {
        let req = self
            .client
            .get(format!("{}/invoices?per_page=50", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let data: PaginatedInvoices = self.parse_response(resp, "GET /invoices").await?;
        Ok(data.data)
    }

    pub async fn invoice_detail(&self, reference: &str) -> CliResult<InvoiceData> {
        let req = self
            .client
            .get(format!("{}/invoices/{}", BASE_URL, reference));
        let resp = self.auth_header(req).send().await?;
        self.parse_response(resp, &format!("GET /invoices/{}", reference))
            .await
    }

    pub async fn api_keys(&self) -> ApiResult<Vec<ApiKeyEntry>> {
        let req = self.client.get(format!("{}/api-keys", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "GET /api-keys — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<ApiKeysWrapper> = serde_json::from_str(&text)?;
        Ok(parsed.data.map(|w| w.api_keys).unwrap_or_default())
    }

    pub async fn update_profile(
        &self,
        name: Option<&str>,
        payment_wallet_address: Option<&str>,
    ) -> ApiResult<ProfileData> {
        let mut body = serde_json::Map::new();
        if let Some(n) = name {
            body.insert("name".into(), serde_json::json!(n));
        }
        if let Some(w) = payment_wallet_address {
            body.insert("payment_wallet_address".into(), serde_json::json!(w));
        }
        let req = self
            .client
            .put(format!("{}/profile", BASE_URL))
            .json(&serde_json::Value::Object(body));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<ProfileData>(resp, "PUT /profile")
            .await
    }

    pub async fn license_regenerate_key(&self, license_key: &str) -> ApiResult<serde_json::Value> {
        self.post_empty(&format!("/licenses/{}/regenerate-key", license_key))
            .await
    }

    pub async fn license_toggle_auth_mode(
        &self,
        license_key: &str,
        auth_mode: &str,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .post(format!(
                "{}/licenses/{}/toggle-auth-mode",
                BASE_URL, license_key
            ))
            .json(&serde_json::json!({ "auth_mode": auth_mode }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(
            resp,
            &format!("POST /licenses/{}/toggle-auth-mode", license_key),
        )
        .await
    }

    pub async fn license_toggle_auto_renewal(
        &self,
        license_key: &str,
    ) -> ApiResult<serde_json::Value> {
        self.post_empty(&format!("/licenses/{}/toggle-auto-renewal", license_key))
            .await
    }

    pub async fn license_add_ip(
        &self,
        license_key: &str,
        ip_address: &str,
        location_id: u64,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .post(format!("{}/licenses/{}/ips", BASE_URL, license_key))
            .json(&serde_json::json!({ "ip_address": ip_address, "location_id": location_id }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(resp, &format!("POST /licenses/{}/ips", license_key))
            .await
    }

    pub async fn license_remove_ip(
        &self,
        license_key: &str,
        ip_address: &str,
        location_id: u64,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .delete(format!("{}/licenses/{}/ips", BASE_URL, license_key))
            .json(&serde_json::json!({ "ip_address": ip_address, "location_id": location_id }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(resp, &format!("DELETE /licenses/{}/ips", license_key))
            .await
    }

    pub async fn license_add_domain(
        &self,
        license_key: &str,
        domain: &str,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .post(format!("{}/licenses/{}/domains", BASE_URL, license_key))
            .json(&serde_json::json!({ "domain": domain }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(resp, &format!("POST /licenses/{}/domains", license_key))
            .await
    }

    pub async fn license_remove_domain(
        &self,
        license_key: &str,
        domain: &str,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .delete(format!("{}/licenses/{}/domains", BASE_URL, license_key))
            .json(&serde_json::json!({ "domain": domain }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(resp, &format!("DELETE /licenses/{}/domains", license_key))
            .await
    }

    pub async fn license_add_devnet_domain(
        &self,
        license_key: &str,
        domain: &str,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .post(format!(
                "{}/licenses/{}/devnet-domains",
                BASE_URL, license_key
            ))
            .json(&serde_json::json!({ "domain": domain }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(
            resp,
            &format!("POST /licenses/{}/devnet-domains", license_key),
        )
        .await
    }

    pub async fn license_remove_devnet_domain(
        &self,
        license_key: &str,
        domain: &str,
    ) -> ApiResult<serde_json::Value> {
        let req = self
            .client
            .delete(format!(
                "{}/licenses/{}/devnet-domains",
                BASE_URL, license_key
            ))
            .json(&serde_json::json!({ "domain": domain }));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(
            resp,
            &format!("DELETE /licenses/{}/devnet-domains", license_key),
        )
        .await
    }

    pub async fn create_api_key(&self, name: &str) -> ApiResult<CreatedApiKey> {
        let req = self
            .client
            .post(format!("{}/api-keys", BASE_URL))
            .json(&serde_json::json!({ "name": name }));
        let resp = self.auth_header(req).send().await?;
        let data: serde_json::Value = self.parse_response(resp, "POST /api-keys").await?;
        unwrap_field(data, "api_key")
    }

    pub async fn update_api_key(
        &self,
        id: u64,
        name: Option<&str>,
        enabled: Option<bool>,
    ) -> ApiResult<ApiKeyEntry> {
        let mut body = serde_json::Map::new();
        if let Some(n) = name {
            body.insert("name".into(), serde_json::json!(n));
        }
        if let Some(e) = enabled {
            body.insert("enabled".into(), serde_json::json!(e));
        }
        let req = self
            .client
            .put(format!("{}/api-keys/{}", BASE_URL, id))
            .json(&serde_json::Value::Object(body));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<ApiKeyEntry>(resp, &format!("PUT /api-keys/{}", id))
            .await
    }

    pub async fn delete_api_key(&self, id: u64) -> ApiResult<String> {
        let req = self.client.delete(format!("{}/api-keys/{}", BASE_URL, id));
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "DELETE /api-keys/{} — HTTP {}: {}",
                id,
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<serde_json::Value> = serde_json::from_str(&text)?;
        Ok(parsed.message.unwrap_or_else(|| "Deleted".into()))
    }

    pub async fn regenerate_api_key(&self, id: u64) -> ApiResult<CreatedApiKey> {
        let req = self
            .client
            .post(format!("{}/api-keys/{}/regenerate", BASE_URL, id));
        let resp = self.auth_header(req).send().await?;
        let data: serde_json::Value = self
            .parse_response(resp, &format!("POST /api-keys/{}/regenerate", id))
            .await?;
        unwrap_field(data, "api_key")
    }

    pub async fn api_key_add_ip(&self, id: u64, ip: &str) -> ApiResult<ApiKeyEntry> {
        let req = self
            .client
            .post(format!("{}/api-keys/{}/ips", BASE_URL, id))
            .json(&serde_json::json!({ "ip": ip }));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<ApiKeyEntry>(resp, &format!("POST /api-keys/{}/ips", id))
            .await
    }

    pub async fn api_key_remove_ip(&self, id: u64, ip: &str) -> ApiResult<ApiKeyEntry> {
        let req = self
            .client
            .delete(format!("{}/api-keys/{}/ips", BASE_URL, id))
            .json(&serde_json::json!({ "ip": ip }));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<ApiKeyEntry>(resp, &format!("DELETE /api-keys/{}/ips", id))
            .await
    }

    pub async fn topup_prepare(
        &self,
        amount: f64,
        wallet_address: &str,
    ) -> ApiResult<TopupPrepareData> {
        let req = self
            .client
            .post(format!("{}/topup/prepare", BASE_URL))
            .json(&serde_json::json!({ "amount": amount, "wallet_address": wallet_address }));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<TopupPrepareData>(resp, "POST /topup/prepare")
            .await
    }

    pub async fn topup_confirm(
        &self,
        transaction: &str,
        wallet_address: &str,
        amount: f64,
    ) -> ApiResult<TopupConfirmData> {
        let req = self.client
            .post(format!("{}/topup/confirm", BASE_URL))
            .json(&serde_json::json!({ "transaction": transaction, "wallet_address": wallet_address, "amount": amount }));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<TopupConfirmData>(resp, "POST /topup/confirm")
            .await
    }

    pub async fn topup_history(&self, page: u32, per_page: u32) -> ApiResult<TopupHistoryData> {
        let req = self.client.get(format!(
            "{}/topup/history?page={}&per_page={}",
            BASE_URL, page, per_page
        ));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<TopupHistoryData>(resp, "GET /topup/history")
            .await
    }

    pub async fn rpc_plans(&self) -> ApiResult<Vec<RpcPlan>> {
        let req = self.client.get(format!("{}/rpc-plans", BASE_URL));
        let resp = self.auth_header(req).send().await?;
        let data: RpcPlansWrapper = self.parse_response(resp, "GET /rpc-plans").await?;
        Ok(data.plans)
    }

    pub async fn orders_validate(
        &self,
        product_slug: &str,
        billing_period: &str,
        location: Option<&str>,
        discount_code: Option<&str>,
    ) -> ApiResult<OrderValidateData> {
        let mut body =
            serde_json::json!({ "product_slug": product_slug, "billing_period": billing_period });
        if let Some(location) = location {
            body["location"] = serde_json::json!(location);
        }
        if let Some(code) = discount_code {
            body["discount_code"] = serde_json::json!(code);
        }
        let req = self
            .client
            .post(format!("{}/orders/validate", BASE_URL))
            .json(&body);
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<OrderValidateData>(resp, "POST /orders/validate")
            .await
    }

    pub async fn orders_purchase(
        &self,
        product_slug: &str,
        billing_period: &str,
        location: Option<&str>,
        discount_code: Option<&str>,
    ) -> ApiResult<OrderPurchaseData> {
        let mut body =
            serde_json::json!({ "product_slug": product_slug, "billing_period": billing_period });
        if let Some(location) = location {
            body["location"] = serde_json::json!(location);
        }
        if let Some(code) = discount_code {
            body["discount_code"] = serde_json::json!(code);
        }
        let req = self
            .client
            .post(format!("{}/orders/purchase", BASE_URL))
            .json(&body);
        let resp = self.auth_header(req).send().await?;
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() && status.as_u16() != 402 {
            return Err(format!(
                "POST /orders/purchase — HTTP {}: {}",
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        if status.as_u16() == 402 {
            return Err(
                "Insufficient balance. Top up first with: orbitflare pay topup <amount>".into(),
            );
        }
        let parsed: ApiResponse<OrderPurchaseData> = serde_json::from_str(&text)?;
        parsed.data.ok_or_else(|| {
            format!(
                "No data in response: {}",
                parsed.message.unwrap_or_default()
            )
            .into()
        })
    }

    pub async fn orders_list(&self, page: u32, per_page: u32) -> ApiResult<OrdersListData> {
        let req = self.client.get(format!(
            "{}/orders?page={}&per_page={}",
            BASE_URL, page, per_page
        ));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<OrdersListData>(resp, "GET /orders")
            .await
    }

    pub async fn order_detail(&self, reference: &str) -> ApiResult<OrderDetailData> {
        let req = self
            .client
            .get(format!("{}/orders/{}", BASE_URL, reference));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<OrderDetailData>(resp, &format!("GET /orders/{}", reference))
            .await
    }

    pub async fn pay_invoice_with_balance(&self, reference: &str) -> ApiResult<PayInvoiceData> {
        let req = self.client.post(format!(
            "{}/invoices/{}/pay-with-balance",
            BASE_URL, reference
        ));
        let resp = self.auth_header(req).send().await?;
        self.parse_response::<PayInvoiceData>(
            resp,
            &format!("POST /invoices/{}/pay-with-balance", reference),
        )
        .await
    }

    async fn post_empty(&self, path: &str) -> ApiResult<serde_json::Value> {
        let req = self.client.post(format!("{}{}", BASE_URL, path));
        let resp = self.auth_header(req).send().await?;
        self.parse_json_response(resp, &format!("POST {}", path))
            .await
    }

    async fn parse_response<T: serde::de::DeserializeOwned + Default>(
        &self,
        resp: reqwest::Response,
        label: &str,
    ) -> ApiResult<T> {
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "{} — HTTP {}: {}",
                label,
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<T> = serde_json::from_str(&text)?;
        parsed
            .data
            .ok_or_else(|| format!("No data in {}: {}", label, text).into())
    }

    async fn parse_json_response(
        &self,
        resp: reqwest::Response,
        label: &str,
    ) -> ApiResult<serde_json::Value> {
        let status = resp.status();
        let text = resp.text().await?;
        if !status.is_success() {
            return Err(format!(
                "{} — HTTP {}: {}",
                label,
                status.as_u16(),
                extract_error(&text)
            )
            .into());
        }
        let parsed: ApiResponse<serde_json::Value> = serde_json::from_str(&text)?;
        Ok(parsed.data.unwrap_or(serde_json::Value::Null))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_documented_envelopes() {
        let profile: ProfileData = unwrap_field(
            serde_json::json!({"profile": {"name": "Ada", "balance": 12.5}}),
            "profile",
        )
        .unwrap();
        assert_eq!(profile.name.as_deref(), Some("Ada"));
        assert_eq!(profile.balance, Some(12.5));

        let bare: ProfileData =
            unwrap_field(serde_json::json!({"name": "Ada"}), "profile").unwrap();
        assert_eq!(bare.name.as_deref(), Some("Ada"));

        let key: CreatedApiKey = unwrap_field(
            serde_json::json!({"api_key": {"id": 7, "name": "ci", "key": "k", "enabled": true}}),
            "api_key",
        )
        .unwrap();
        assert_eq!(key.id, Some(7));
        assert_eq!(key.key.as_deref(), Some("k"));
    }

    #[test]
    fn parses_documented_invoice_list() {
        let body = r#"{"success":true,"data":{"data":[{"reference":"INV26A1B2C3","type":"renewal","status":"pending","currency":"USD","billing_total":49.0,"billing_balance":49.0,"due_date":"2026-11-01","created_at":"2026-10-01","licenses":[]}],"current_page":1,"last_page":1,"per_page":15,"total":1}}"#;
        let parsed: ApiResponse<PaginatedInvoices> = serde_json::from_str(body).unwrap();
        let inv = &parsed.data.unwrap().data[0];
        assert_eq!(inv.reference.as_deref(), Some("INV26A1B2C3"));
        assert_eq!(inv.billing_total, Some(49.0));
        assert_eq!(inv.billing_balance, Some(49.0));
        assert_eq!(inv.invoice_type.as_deref(), Some("renewal"));
    }

    #[test]
    fn reads_plan_locations() {
        let plan: RpcPlan = serde_json::from_value(serde_json::json!({
            "slug": "growth",
            "location_required": true,
            "locations": [
                {"value": "ams", "label": "Amsterdam", "country_code": "NL", "in_stock": true},
                {"value": "fra", "label": "Frankfurt", "in_stock": false}
            ]
        }))
        .unwrap();
        assert!(plan.location_required);
        assert_eq!(plan.locations.len(), 2);
        assert!(!plan.locations[1].in_stock);

        let older: RpcPlan = serde_json::from_value(serde_json::json!({"slug": "dev"})).unwrap();
        assert!(!older.location_required);
        assert!(older.locations.is_empty());
    }
}
