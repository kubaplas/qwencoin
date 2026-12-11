#![allow(unused_imports)]
use odra_wasm_client::wasm_bindgen;
use odra_wasm_client::wasm_bindgen_futures;
use odra_wasm_client::JsValueSerdeExt;
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
pub struct QwencoinWasmClient {
    wasm_client: odra_wasm_client::OdraWasmClient,
    address: odra_wasm_client::types::Address,
}
#[wasm_bindgen]
impl QwencoinWasmClient {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "wasmClient")] wasm_client: &odra_wasm_client::OdraWasmClient,
        address: &odra_wasm_client::types::Address,
    ) -> Self {
        QwencoinWasmClient {
            wasm_client: wasm_client.clone(),
            address: address.clone(),
        }
    }
    #[doc = "Mints QWC for the caller: pay CSPR, receive `tokens_per_cspr` raw QWC per 1 CSPR paid. The payment is forwarded to the admin in the same transaction, so the contract never holds a balance."]
    #[wasm_bindgen(js_name = "mint")]
    pub async fn mint(
        &self,
        #[wasm_bindgen(js_name = "attachedValue")] attached_value: &odra_wasm_client::types::U512,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self.wasm_client
            .call_payable_entry_point(
                *self.address,
                "mint",
                odra_wasm_client::casper_types::runtime_args! {},
                **attached_value,
            )
            .await
    }
    #[doc = "Sets the minting price: raw QWC minted per 1 CSPR paid. Only the admin."]
    #[wasm_bindgen(js_name = "setTokensPerCspr")]
    pub async fn set_tokens_per_cspr(
        &self,
        #[wasm_bindgen(js_name = "newRate")] new_rate: &odra_wasm_client::types::U256,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self . wasm_client . call_entry_point (* self . address , "set_tokens_per_cspr" , odra_wasm_client :: casper_types :: runtime_args ! { "new_rate" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: casper_types :: U256 > :: into_odra_value (new_rate . clone ()) ? }) . await
    }
    #[doc = "The admin account: the deployer, which receives the CSPR paid for minting."]
    #[wasm_bindgen(js_name = "admin")]
    pub async fn admin(&self) -> Result<odra_wasm_client::types::Address, JsError> {
        self . wasm_client . call_entry_point_with_proxy :: < odra_wasm_client :: types :: Address , odra_wasm_client :: OdraAddress > (* self . address , "admin" , odra_wasm_client :: casper_types :: runtime_args ! { }) . await
    }
    #[doc = "The current minting price: raw QWC minted per 1 CSPR paid."]
    #[wasm_bindgen(js_name = "tokensPerCspr")]
    pub async fn tokens_per_cspr(&self) -> Result<odra_wasm_client::types::U256, JsError> {
        self . wasm_client . call_entry_point_with_proxy :: < odra_wasm_client :: types :: U256 , odra_wasm_client :: casper_types :: U256 > (* self . address , "tokens_per_cspr" , odra_wasm_client :: casper_types :: runtime_args ! { }) . await
    }
    #[doc = "Returns the name of the token."]
    #[wasm_bindgen(js_name = "name")]
    pub async fn name(&self) -> Result<String, JsError> {
        self.wasm_client
            .call_entry_point_with_proxy::<String, String>(
                *self.address,
                "name",
                odra_wasm_client::casper_types::runtime_args! {},
            )
            .await
    }
    #[doc = "Returns the symbol of the token."]
    #[wasm_bindgen(js_name = "symbol")]
    pub async fn symbol(&self) -> Result<String, JsError> {
        self.wasm_client
            .call_entry_point_with_proxy::<String, String>(
                *self.address,
                "symbol",
                odra_wasm_client::casper_types::runtime_args! {},
            )
            .await
    }
    #[doc = "Returns the number of decimals the token uses."]
    #[wasm_bindgen(js_name = "decimals")]
    pub async fn decimals(&self) -> Result<u8, JsError> {
        self.wasm_client
            .call_entry_point_with_proxy::<u8, u8>(
                *self.address,
                "decimals",
                odra_wasm_client::casper_types::runtime_args! {},
            )
            .await
    }
    #[doc = "Returns the total supply of the token."]
    #[wasm_bindgen(js_name = "totalSupply")]
    pub async fn total_supply(&self) -> Result<odra_wasm_client::types::U256, JsError> {
        self . wasm_client . call_entry_point_with_proxy :: < odra_wasm_client :: types :: U256 , odra_wasm_client :: casper_types :: U256 > (* self . address , "total_supply" , odra_wasm_client :: casper_types :: runtime_args ! { }) . await
    }
    #[doc = "Returns the balance of the given address."]
    #[wasm_bindgen(js_name = "balanceOf")]
    pub async fn balance_of(
        &self,
        #[wasm_bindgen(js_name = "address")] address: &odra_wasm_client::types::Address,
    ) -> Result<odra_wasm_client::types::U256, JsError> {
        self . wasm_client . call_entry_point_with_proxy :: < odra_wasm_client :: types :: U256 , odra_wasm_client :: casper_types :: U256 > (* self . address , "balance_of" , odra_wasm_client :: casper_types :: runtime_args ! { "address" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (address . clone ()) ? }) . await
    }
    #[doc = "Returns the amount of tokens the owner has allowed the spender to spend."]
    #[wasm_bindgen(js_name = "allowance")]
    pub async fn allowance(
        &self,
        #[wasm_bindgen(js_name = "owner")] owner: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "spender")] spender: &odra_wasm_client::types::Address,
    ) -> Result<odra_wasm_client::types::U256, JsError> {
        self . wasm_client . call_entry_point_with_proxy :: < odra_wasm_client :: types :: U256 , odra_wasm_client :: casper_types :: U256 > (* self . address , "allowance" , odra_wasm_client :: casper_types :: runtime_args ! { "owner" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (owner . clone ()) ? , "spender" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (spender . clone ()) ? }) . await
    }
    #[doc = "Approves the spender to spend the given amount of tokens on behalf of the caller."]
    #[wasm_bindgen(js_name = "approve")]
    pub async fn approve(
        &self,
        #[wasm_bindgen(js_name = "spender")] spender: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: &odra_wasm_client::types::U256,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self . wasm_client . call_entry_point (* self . address , "approve" , odra_wasm_client :: casper_types :: runtime_args ! { "spender" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (spender . clone ()) ? , "amount" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: casper_types :: U256 > :: into_odra_value (amount . clone ()) ? }) . await
    }
    #[doc = "Decreases the allowance of the spender by the given amount."]
    #[wasm_bindgen(js_name = "decreaseAllowance")]
    pub async fn decrease_allowance(
        &self,
        #[wasm_bindgen(js_name = "spender")] spender: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "decrBy")] decr_by: &odra_wasm_client::types::U256,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self . wasm_client . call_entry_point (* self . address , "decrease_allowance" , odra_wasm_client :: casper_types :: runtime_args ! { "spender" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (spender . clone ()) ? , "decr_by" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: casper_types :: U256 > :: into_odra_value (decr_by . clone ()) ? }) . await
    }
    #[doc = "Increases the allowance of the spender by the given amount."]
    #[wasm_bindgen(js_name = "increaseAllowance")]
    pub async fn increase_allowance(
        &self,
        #[wasm_bindgen(js_name = "spender")] spender: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "incBy")] inc_by: &odra_wasm_client::types::U256,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self . wasm_client . call_entry_point (* self . address , "increase_allowance" , odra_wasm_client :: casper_types :: runtime_args ! { "spender" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (spender . clone ()) ? , "inc_by" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: casper_types :: U256 > :: into_odra_value (inc_by . clone ()) ? }) . await
    }
    #[doc = "Transfers tokens from the caller to the recipient."]
    #[wasm_bindgen(js_name = "transfer")]
    pub async fn transfer(
        &self,
        #[wasm_bindgen(js_name = "recipient")] recipient: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: &odra_wasm_client::types::U256,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self . wasm_client . call_entry_point (* self . address , "transfer" , odra_wasm_client :: casper_types :: runtime_args ! { "recipient" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (recipient . clone ()) ? , "amount" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: casper_types :: U256 > :: into_odra_value (amount . clone ()) ? }) . await
    }
    #[doc = "Transfers tokens from the owner to the recipient using the spender's allowance."]
    #[wasm_bindgen(js_name = "transferFrom")]
    pub async fn transfer_from(
        &self,
        #[wasm_bindgen(js_name = "owner")] owner: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "recipient")] recipient: &odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: &odra_wasm_client::types::U256,
    ) -> Result<odra_wasm_client::cspr_click::TransactionResult, JsError> {
        self . wasm_client . call_entry_point (* self . address , "transfer_from" , odra_wasm_client :: casper_types :: runtime_args ! { "owner" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (owner . clone ()) ? , "recipient" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: OdraAddress > :: into_odra_value (recipient . clone ()) ? , "amount" => odra_wasm_client :: types :: IntoOdraValue :: < odra_wasm_client :: casper_types :: U256 > :: into_odra_value (amount . clone ()) ? }) . await
    }
}
#[wasm_bindgen]
#[derive(Debug, Clone)]
pub enum QwencoinErrors {
    #[doc = "The minting amount did not fit the arithmetic (overflow)."]
    AmountOverflow = 4isize,
    #[doc = "The caller is not the new owner."]
    CallerNotTheNewOwner = 20002isize,
    #[doc = "The caller is not the owner."]
    CallerNotTheOwner = 20001isize,
    #[doc = "The user cannot target themselves."]
    CannotTargetSelfUser = 60003isize,
    #[doc = "Spender does not have enough allowance approved."]
    InsufficientAllowance = 60002isize,
    #[doc = "Spender does not have enough balance."]
    InsufficientBalance = 60001isize,
    #[doc = "The role is missing."]
    MissingRole = 20003isize,
    #[doc = "The minting price was never set."]
    NotInitialized = 1isize,
    #[doc = "The owner is not set."]
    OwnerNotSet = 20000isize,
    #[doc = "The role cannot be renounced for another address."]
    RoleRenounceForAnotherAddress = 20004isize,
    #[doc = "The payment was too small to mint even one raw QWC."]
    ZeroAmount = 3isize,
    #[doc = "A mint was attempted without any CSPR attached."]
    ZeroPayment = 2isize,
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct IncreaseAllowance {
    #[wasm_bindgen(js_name = "owner")]
    owner: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "spender")]
    spender: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "allowance")]
    allowance: odra_wasm_client::casper_types::U256,
    #[wasm_bindgen(js_name = "incBy")]
    inc_by: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl IncreaseAllowance {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "owner")] owner: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "spender")] spender: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "allowance")] allowance: odra_wasm_client::types::U256,
        #[wasm_bindgen(js_name = "incBy")] inc_by: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(owner)?,
            spender: odra_wasm_client::types::IntoOdraValue::into_odra_value(spender)?,
            allowance: odra_wasm_client::types::IntoOdraValue::into_odra_value(allowance)?,
            inc_by: odra_wasm_client::types::IntoOdraValue::into_odra_value(inc_by)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_owner(&mut self, value: odra_wasm_client::types::Address) {
        self.owner = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn owner(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.owner.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_spender(&mut self, value: odra_wasm_client::types::Address) {
        self.spender = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn spender(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.spender.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_allowance(&mut self, value: odra_wasm_client::types::U256) {
        self.allowance = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn allowance(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.allowance.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_inc_by(&mut self, value: odra_wasm_client::types::U256) {
        self.inc_by = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn inc_by(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.inc_by.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for IncreaseAllowance {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (spender, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (allowance, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (inc_by, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                owner,
                spender,
                allowance,
                inc_by,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for IncreaseAllowance {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.owner)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.spender)?);
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.allowance)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.inc_by)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.owner.serialized_length();
        result += self.spender.serialized_length();
        result += self.allowance.serialized_length();
        result += self.inc_by.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for IncreaseAllowance {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<IncreaseAllowance> for IncreaseAllowance {
    fn into_odra_value(self) -> Result<IncreaseAllowance, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<IncreaseAllowance> for IncreaseAllowance {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct Mint {
    #[wasm_bindgen(js_name = "recipient")]
    recipient: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "amount")]
    amount: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl Mint {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "recipient")] recipient: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            recipient: odra_wasm_client::types::IntoOdraValue::into_odra_value(recipient)?,
            amount: odra_wasm_client::types::IntoOdraValue::into_odra_value(amount)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_recipient(&mut self, value: odra_wasm_client::types::Address) {
        self.recipient = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn recipient(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.recipient.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_amount(&mut self, value: odra_wasm_client::types::U256) {
        self.amount = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn amount(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.amount.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for Mint {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (recipient, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (amount, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((Self { recipient, amount }, bytes))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for Mint {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.recipient)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.amount)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.recipient.serialized_length();
        result += self.amount.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for Mint {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<Mint> for Mint {
    fn into_odra_value(self) -> Result<Mint, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<Mint> for Mint {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct TokensMinted {
    #[wasm_bindgen(js_name = "minter")]
    minter: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "amount")]
    amount: odra_wasm_client::casper_types::U256,
    #[wasm_bindgen(js_name = "paid")]
    paid: odra_wasm_client::casper_types::U512,
}
#[wasm_bindgen]
impl TokensMinted {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "minter")] minter: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: odra_wasm_client::types::U256,
        #[wasm_bindgen(js_name = "paid")] paid: odra_wasm_client::types::U512,
    ) -> Result<Self, JsError> {
        Ok(Self {
            minter: odra_wasm_client::types::IntoOdraValue::into_odra_value(minter)?,
            amount: odra_wasm_client::types::IntoOdraValue::into_odra_value(amount)?,
            paid: odra_wasm_client::types::IntoOdraValue::into_odra_value(paid)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_minter(&mut self, value: odra_wasm_client::types::Address) {
        self.minter = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn minter(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.minter.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_amount(&mut self, value: odra_wasm_client::types::U256) {
        self.amount = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn amount(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.amount.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_paid(&mut self, value: odra_wasm_client::types::U512) {
        self.paid = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn paid(&self) -> odra_wasm_client::types::U512 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.paid.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for TokensMinted {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (minter, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (amount, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (paid, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                minter,
                amount,
                paid,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for TokensMinted {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.minter)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.amount)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.paid)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.minter.serialized_length();
        result += self.amount.serialized_length();
        result += self.paid.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for TokensMinted {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<TokensMinted> for TokensMinted {
    fn into_odra_value(self) -> Result<TokensMinted, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<TokensMinted> for TokensMinted {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct Transfer {
    #[wasm_bindgen(js_name = "sender")]
    sender: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "recipient")]
    recipient: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "amount")]
    amount: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl Transfer {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "sender")] sender: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "recipient")] recipient: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            sender: odra_wasm_client::types::IntoOdraValue::into_odra_value(sender)?,
            recipient: odra_wasm_client::types::IntoOdraValue::into_odra_value(recipient)?,
            amount: odra_wasm_client::types::IntoOdraValue::into_odra_value(amount)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_sender(&mut self, value: odra_wasm_client::types::Address) {
        self.sender = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn sender(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.sender.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_recipient(&mut self, value: odra_wasm_client::types::Address) {
        self.recipient = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn recipient(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.recipient.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_amount(&mut self, value: odra_wasm_client::types::U256) {
        self.amount = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn amount(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.amount.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for Transfer {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (sender, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (recipient, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (amount, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                sender,
                recipient,
                amount,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for Transfer {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.sender)?);
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.recipient)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.amount)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.sender.serialized_length();
        result += self.recipient.serialized_length();
        result += self.amount.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for Transfer {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<Transfer> for Transfer {
    fn into_odra_value(self) -> Result<Transfer, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<Transfer> for Transfer {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct DecreaseAllowance {
    #[wasm_bindgen(js_name = "owner")]
    owner: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "spender")]
    spender: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "allowance")]
    allowance: odra_wasm_client::casper_types::U256,
    #[wasm_bindgen(js_name = "decrBy")]
    decr_by: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl DecreaseAllowance {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "owner")] owner: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "spender")] spender: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "allowance")] allowance: odra_wasm_client::types::U256,
        #[wasm_bindgen(js_name = "decrBy")] decr_by: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(owner)?,
            spender: odra_wasm_client::types::IntoOdraValue::into_odra_value(spender)?,
            allowance: odra_wasm_client::types::IntoOdraValue::into_odra_value(allowance)?,
            decr_by: odra_wasm_client::types::IntoOdraValue::into_odra_value(decr_by)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_owner(&mut self, value: odra_wasm_client::types::Address) {
        self.owner = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn owner(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.owner.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_spender(&mut self, value: odra_wasm_client::types::Address) {
        self.spender = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn spender(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.spender.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_allowance(&mut self, value: odra_wasm_client::types::U256) {
        self.allowance = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn allowance(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.allowance.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_decr_by(&mut self, value: odra_wasm_client::types::U256) {
        self.decr_by = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn decr_by(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.decr_by.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for DecreaseAllowance {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (spender, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (allowance, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (decr_by, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                owner,
                spender,
                allowance,
                decr_by,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for DecreaseAllowance {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.owner)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.spender)?);
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.allowance)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.decr_by)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.owner.serialized_length();
        result += self.spender.serialized_length();
        result += self.allowance.serialized_length();
        result += self.decr_by.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for DecreaseAllowance {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<DecreaseAllowance> for DecreaseAllowance {
    fn into_odra_value(self) -> Result<DecreaseAllowance, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<DecreaseAllowance> for DecreaseAllowance {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct OwnershipTransferred {
    #[wasm_bindgen(js_name = "previousOwner")]
    previous_owner: Option<odra_wasm_client::OdraAddress>,
    #[wasm_bindgen(js_name = "newOwner")]
    new_owner: Option<odra_wasm_client::OdraAddress>,
}
#[wasm_bindgen]
impl OwnershipTransferred {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "previousOwner")] previous_owner: Option<
            odra_wasm_client::types::Address,
        >,
        #[wasm_bindgen(js_name = "newOwner")] new_owner: Option<odra_wasm_client::types::Address>,
    ) -> Result<Self, JsError> {
        Ok(Self {
            previous_owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(
                previous_owner,
            )?,
            new_owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(new_owner)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_previous_owner(&mut self, value: Option<odra_wasm_client::types::Address>) {
        self.previous_owner =
            odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn previous_owner(&self) -> Option<odra_wasm_client::types::Address> {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.previous_owner.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_new_owner(&mut self, value: Option<odra_wasm_client::types::Address>) {
        self.new_owner = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn new_owner(&self) -> Option<odra_wasm_client::types::Address> {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.new_owner.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for OwnershipTransferred {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (previous_owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (new_owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                previous_owner,
                new_owner,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for OwnershipTransferred {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(
            odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.previous_owner)?,
        );
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.new_owner)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.previous_owner.serialized_length();
        result += self.new_owner.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for OwnershipTransferred {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<OwnershipTransferred> for OwnershipTransferred {
    fn into_odra_value(self) -> Result<OwnershipTransferred, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<OwnershipTransferred> for OwnershipTransferred {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct PriceChanged {
    #[wasm_bindgen(js_name = "oldRate")]
    old_rate: odra_wasm_client::casper_types::U256,
    #[wasm_bindgen(js_name = "newRate")]
    new_rate: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl PriceChanged {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "oldRate")] old_rate: odra_wasm_client::types::U256,
        #[wasm_bindgen(js_name = "newRate")] new_rate: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            old_rate: odra_wasm_client::types::IntoOdraValue::into_odra_value(old_rate)?,
            new_rate: odra_wasm_client::types::IntoOdraValue::into_odra_value(new_rate)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_old_rate(&mut self, value: odra_wasm_client::types::U256) {
        self.old_rate = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn old_rate(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.old_rate.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_new_rate(&mut self, value: odra_wasm_client::types::U256) {
        self.new_rate = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn new_rate(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.new_rate.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for PriceChanged {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (old_rate, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (new_rate, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((Self { old_rate, new_rate }, bytes))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for PriceChanged {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.old_rate)?);
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.new_rate)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.old_rate.serialized_length();
        result += self.new_rate.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for PriceChanged {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<PriceChanged> for PriceChanged {
    fn into_odra_value(self) -> Result<PriceChanged, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<PriceChanged> for PriceChanged {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct TransferFrom {
    #[wasm_bindgen(js_name = "spender")]
    spender: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "owner")]
    owner: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "recipient")]
    recipient: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "amount")]
    amount: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl TransferFrom {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "spender")] spender: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "owner")] owner: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "recipient")] recipient: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            spender: odra_wasm_client::types::IntoOdraValue::into_odra_value(spender)?,
            owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(owner)?,
            recipient: odra_wasm_client::types::IntoOdraValue::into_odra_value(recipient)?,
            amount: odra_wasm_client::types::IntoOdraValue::into_odra_value(amount)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_spender(&mut self, value: odra_wasm_client::types::Address) {
        self.spender = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn spender(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.spender.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_owner(&mut self, value: odra_wasm_client::types::Address) {
        self.owner = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn owner(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.owner.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_recipient(&mut self, value: odra_wasm_client::types::Address) {
        self.recipient = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn recipient(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.recipient.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_amount(&mut self, value: odra_wasm_client::types::U256) {
        self.amount = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn amount(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.amount.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for TransferFrom {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (spender, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (recipient, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (amount, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                spender,
                owner,
                recipient,
                amount,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for TransferFrom {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.spender)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.owner)?);
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.recipient)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.amount)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.spender.serialized_length();
        result += self.owner.serialized_length();
        result += self.recipient.serialized_length();
        result += self.amount.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for TransferFrom {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<TransferFrom> for TransferFrom {
    fn into_odra_value(self) -> Result<TransferFrom, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<TransferFrom> for TransferFrom {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct SetAllowance {
    #[wasm_bindgen(js_name = "owner")]
    owner: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "spender")]
    spender: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "allowance")]
    allowance: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl SetAllowance {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "owner")] owner: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "spender")] spender: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "allowance")] allowance: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(owner)?,
            spender: odra_wasm_client::types::IntoOdraValue::into_odra_value(spender)?,
            allowance: odra_wasm_client::types::IntoOdraValue::into_odra_value(allowance)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_owner(&mut self, value: odra_wasm_client::types::Address) {
        self.owner = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn owner(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.owner.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_spender(&mut self, value: odra_wasm_client::types::Address) {
        self.spender = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn spender(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.spender.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_allowance(&mut self, value: odra_wasm_client::types::U256) {
        self.allowance = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn allowance(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.allowance.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for SetAllowance {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (spender, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (allowance, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((
            Self {
                owner,
                spender,
                allowance,
            },
            bytes,
        ))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for SetAllowance {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.owner)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.spender)?);
        result
            .extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.allowance)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.owner.serialized_length();
        result += self.spender.serialized_length();
        result += self.allowance.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for SetAllowance {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<SetAllowance> for SetAllowance {
    fn into_odra_value(self) -> Result<SetAllowance, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<SetAllowance> for SetAllowance {
    fn to_wasm_value(self) -> Self {
        self
    }
}
#[doc = ""]
#[derive(Debug, Clone, serde :: Serialize, serde :: Deserialize)]
#[wasm_bindgen(getter_with_clone)]
pub struct Burn {
    #[wasm_bindgen(js_name = "owner")]
    owner: odra_wasm_client::OdraAddress,
    #[wasm_bindgen(js_name = "amount")]
    amount: odra_wasm_client::casper_types::U256,
}
#[wasm_bindgen]
impl Burn {
    #[wasm_bindgen(constructor)]
    pub fn new(
        #[wasm_bindgen(js_name = "owner")] owner: odra_wasm_client::types::Address,
        #[wasm_bindgen(js_name = "amount")] amount: odra_wasm_client::types::U256,
    ) -> Result<Self, JsError> {
        Ok(Self {
            owner: odra_wasm_client::types::IntoOdraValue::into_odra_value(owner)?,
            amount: odra_wasm_client::types::IntoOdraValue::into_odra_value(amount)?,
        })
    }
    #[wasm_bindgen(js_name = "toJson")]
    pub fn to_json(&self) -> JsValue {
        JsValue::from_serde(self).unwrap_or(JsValue::null())
    }
    #[wasm_bindgen(setter)]
    pub fn set_owner(&mut self, value: odra_wasm_client::types::Address) {
        self.owner = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn owner(&self) -> odra_wasm_client::types::Address {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.owner.clone())
    }
    #[wasm_bindgen(setter)]
    pub fn set_amount(&mut self, value: odra_wasm_client::types::U256) {
        self.amount = odra_wasm_client::types::IntoOdraValue::into_odra_value(value).unwrap();
    }
    #[wasm_bindgen(getter)]
    pub fn amount(&self) -> odra_wasm_client::types::U256 {
        odra_wasm_client::types::IntoWasmValue::to_wasm_value(self.amount.clone())
    }
}
impl odra_wasm_client::casper_types::bytesrepr::FromBytes for Burn {
    fn from_bytes(
        bytes: &[u8],
    ) -> Result<(Self, &[u8]), odra_wasm_client::casper_types::bytesrepr::Error> {
        let (owner, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        let (amount, bytes) =
            odra_wasm_client::casper_types::bytesrepr::FromBytes::from_bytes(bytes)?;
        Ok((Self { owner, amount }, bytes))
    }
}
impl odra_wasm_client::casper_types::bytesrepr::ToBytes for Burn {
    fn to_bytes(&self) -> Result<Vec<u8>, odra_wasm_client::casper_types::bytesrepr::Error> {
        let mut result = Vec::with_capacity(self.serialized_length());
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.owner)?);
        result.extend(odra_wasm_client::casper_types::bytesrepr::ToBytes::to_bytes(&self.amount)?);
        Ok(result)
    }
    fn serialized_length(&self) -> usize {
        let mut result = 0;
        result += self.owner.serialized_length();
        result += self.amount.serialized_length();
        result
    }
}
impl odra_wasm_client::casper_types::CLTyped for Burn {
    fn cl_type() -> odra_wasm_client::casper_types::CLType {
        odra_wasm_client::casper_types::CLType::Any
    }
}
impl odra_wasm_client::types::IntoOdraValue<Burn> for Burn {
    fn into_odra_value(self) -> Result<Burn, JsError> {
        Ok(self)
    }
}
impl odra_wasm_client::types::IntoWasmValue<Burn> for Burn {
    fn to_wasm_value(self) -> Self {
        self
    }
}
