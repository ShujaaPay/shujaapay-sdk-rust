use serde::Serialize;
use serde_json::Value;

pub struct Client {
    api_key: String,
    base_url: String,
    http_client: reqwest::Client,
}

impl Client {
    pub fn new(api_key: String) -> Self {
        Self {
            api_key,
            base_url: "https://api.shujaapay.me/api/b2b".to_string(),
            http_client: reqwest::Client::new(),
        }
    }

    async fn post<T: Serialize>(&self, path: &str, payload: T) -> Result<Value, reqwest::Error> {
        let url = format!("{}{}", self.base_url, path);
        let res = self.http_client.post(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&payload)
            .send()
            .await?;
        res.json::<Value>().await
    }

    pub async fn create_checkout_session(&self, amount: f64, currency: &str, customer_email: &str, redirect_url: &str) -> Result<Value, reqwest::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            amount: f64,
            currency: &'a str,
            #[serde(rename = "customerEmail")]
            customer_email: &'a str,
            #[serde(rename = "redirectUrl")]
            redirect_url: &'a str,
        }
        self.post("/checkouts", Payload { amount, currency, customer_email, redirect_url }).await
    }

    pub async fn create_ledger_account(&self, customer_id: &str, customer_name: &str, currency: &str) -> Result<Value, reqwest::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            #[serde(rename = "customerId")]
            customer_id: &'a str,
            #[serde(rename = "customerName")]
            customer_name: &'a str,
            currency: &'a str,
        }
        self.post("/ledger/accounts", Payload { customer_id, customer_name, currency }).await
    }

    pub async fn transfer_ledger_funds(&self, debit_account_id: &str, credit_account_id: &str, amount: f64) -> Result<Value, reqwest::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            #[serde(rename = "debitAccountId")]
            debit_account_id: &'a str,
            #[serde(rename = "creditAccountId")]
            credit_account_id: &'a str,
            amount: f64,
        }
        self.post("/ledger/transfers", Payload { debit_account_id, credit_account_id, amount }).await
    }

    pub async fn register_payment_pointer(&self, customer_id: &str, customer_name: &str, currency: &str) -> Result<Value, reqwest::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            #[serde(rename = "customerId")]
            customer_id: &'a str,
            #[serde(rename = "customerName")]
            customer_name: &'a str,
            currency: &'a str,
        }
        self.post("/ilp/pointers", Payload { customer_id, customer_name, currency }).await
    }

    pub async fn create_crypto_wallet(&self, customer_id: &str, customer_name: &str, blockchain: &str) -> Result<Value, reqwest::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            #[serde(rename = "customerId")]
            customer_id: &'a str,
            #[serde(rename = "customerName")]
            customer_name: &'a str,
            blockchain: &'a str,
        }
        self.post("/crypto/wallets", Payload { customer_id, customer_name, blockchain }).await
    }

    pub async fn execute_stk_push_to_crypto(&self, phone_number: &str, amount_kes: f64, destination_crypto_wallet_id: &str) -> Result<Value, reqwest::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            #[serde(rename = "phoneNumber")]
            phone_number: &'a str,
            #[serde(rename = "amountKes")]
            amount_kes: f64,
            #[serde(rename = "destinationCryptoWalletId")]
            destination_crypto_wallet_id: &'a str,
        }
        self.post("/hybrid/cash-in", Payload { phone_number, amount_kes, destination_crypto_wallet_id }).await
    }
}
