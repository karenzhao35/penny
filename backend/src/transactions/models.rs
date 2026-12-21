use serde::{Deserialize, Serialize};
use sqlx::{Type, FromRow};
use chrono::{DateTime, Utc, NaiveDate};
use uuid::Uuid;


#[derive(Debug, Deserialize)]
pub struct GetTransactionsRequest {
    pub rule_id: Option<Uuid>,
    pub r#type: Option<TransactionType>,
    pub category: Option<TransactionCategory>,
    pub source: Option<TransactionSource>,
}

#[derive(Debug, Serialize)]
pub struct GetTransactionsResponse {
    pub transactions: Vec<Transaction>
}

#[derive(Debug, Deserialize)]
pub struct CreateTransactionsRequest {
    pub name: String,
    pub amount_cents: i64,
    pub r#type: TransactionType,
    pub category: TransactionCategory,
    pub source: TransactionSource,
    pub occurred_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Transaction {
    pub id: Uuid,
    pub user_id: Uuid,
    pub rule_id: Option<Uuid>,
    pub name: String,
    pub amount_cents: i64,
    pub r#type: TransactionType,
    pub category: TransactionCategory,
    pub source: TransactionSource,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TransactionRule {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub amount_cents: i64,
    pub r#type: TransactionType,
    pub category: TransactionCategory,
    pub frequency: RecurrenceFrequency,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "transaction_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TransactionType {
    Income,
    Expense,
    Transfer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "transaction_source", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TransactionSource {
    Manual,
    ApplePay,
    BankNotification,
    RecurringTransaction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "budget_bucket", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum BudgetBucket {
    Needs,
    Lifestyle,
    Family,
    FinancialGoals,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "recurrence_frequency", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum RecurrenceFrequency {
    Daily,
    Weekly,
    Biweekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "transaction_category", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TransactionCategory {
    Housing,
    Utilities,
    Health,
    Grocery,
    Transportation,
    DebtRepayment,

    Dining,
    Cafe,
    Entertainment,
    Shopping,
    Hobby,
    Other,

    Pet,
    Family,
    Gift,

    Investment,

    Income,
}
