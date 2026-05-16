// import Serde, so that type can be serialized and deserialized
use serde::{ Serialize, Deserialize, Serializer, Deserializer };

// import custom enumeration, so that is can be lined up properly.
use crate::transaction_type::TransactionType;

// import chrono crate, so that ate can be included in seriallization and properly set.
use chrono::prelude::*;

// import OrderedFloat, so that transactions can be compared by amount
use ordered_float::OrderedFloat;

// import to use regex verification
use regex::Regex;

// import to allow formatting as string.
use std::fmt;

/// Represent a transaction made.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialOrd, Ord)]
pub struct Transaction {
    #[serde(with = "transaction_date_format")]
    #[serde(default = "today")]
    pub date: NaiveDate,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub vendor: String,
    #[serde(default = "String::new", skip_serializing_if = "String::is_empty")]
    pub memo: String,
    #[serde(default = "default_float")]
    pub amount: OrderedFloat<f64>,
    #[serde(rename = "type")]
    pub transaction_type: TransactionType,
    #[serde(default = "default_reconciled", skip_serializing_if = "is_default_reconciled")]
    pub is_reconciled: bool
}

impl Transaction {
    /// create empty Transaction object.
    /* pub fn new() -> Transaction {
        /* Transaction {
            date: Local::now(),
            check_number: None,
            category: None,
            vendor: String::new(),
            memo: String::new(),
            amount: default_float(),
            transaction_type: TransactionType::Withdrawal,
            is_reconciled: default_reconciled()

        } */
    }

    /// create a transaction directly from a string.
    pub fn from_string(s: &str) -> Transaction {
        let components: Vec<&str> = s.split('\t').collect();

        /* Transaction {
            date: if let Ok(transaction_date) = components[0].to_string().local_datetime() {
                transaction_date
            } else {
                Local::now()
            },
            check_number: if components[1].to_string().is_empty() {
                None
            } else {
                if let Ok(value) = components[1].parse::<u32>() {
                    Some(value)
                } else {
                    None
                }
            },
            category: if components[3].to_string().is_empty() {
                None
            } else {
                Some(components[3].to_string())
            },
            vendor: components[4].to_string(),
            memo: components[5].to_string(),
            amount: if components[6].to_string().is_empty() {
                OrderedFloat(components[7].parse::<f64>().ok().unwrap_or_else(|| 0.0))
            } else {
                OrderedFloat(components[6].parse::<f64>().ok().unwrap_or_else(|| 0.0))
            },
            transaction_type: if components[6].to_string().is_empty() {
                TransactionType::Withdrawal
            } else {
                TransactionType::Deposit
            },
            is_reconciled: components[2].to_string() == "Y"
        } */
    } */

    /// presents a string version of the transaction.
    pub fn to_string(&self) -> String {
        let mut transaction_string = String::new();

        let date_string = format!("{}\t", self.date.format("%Y-%m-%d"));

        transaction_string.push_str(&date_string);

        if let Some(check_number) = self.check_number {
            let check_number_string = format!("{}\t", check_number);
            transaction_string.push_str(&check_number_string);
        } else {
            transaction_string.push_str("\t");
        }

        transaction_string.push_str(if self.is_reconciled {
            "Y\t"
        } else { "N\t" });

        if let Some(category) = self.category.clone() {
            let category_string = format!("{}\t", category);

            transaction_string.push_str(&category_string);
        } else {
            transaction_string.push_str("\t");
        }

        let vendor_string = format!("{}\t", self.vendor);

        transaction_string.push_str(&vendor_string);

        let memo_string = format!("{}\t", self.memo);

        transaction_string.push_str(&memo_string);

        let amount_string = if let TransactionType::Withdrawal = self.transaction_type {
            format!("\t{:.2}", self.amount)
        } else {
            format!("{:.2}\t", self.amount)
        };

        transaction_string.push_str(&amount_string);

        return transaction_string;
    }
}

// implement trait need to deal with equality
impl PartialEq for Transaction {
    fn eq(&self, other: &Self) -> bool {
        self.date == other.date && 
        self.check_number == other.check_number &&
        self.category == other.category &&
        self.vendor == other.vendor &&
        self.memo == other.memo &&
        self.amount == other.amount &&
        self.transaction_type == other.transaction_type &&
        self.is_reconciled == other.is_reconciled
    }
}

// implement trait needed to display item as string
impl fmt::Display for Transaction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[derive(Default)]
pub struct TransactionBuilder {
    date: Option<NaiveDate>,
    check_number: Option<u32>,
    category: Option<String>,
    vendor: Option<String>,
    memo: Option<String>,
    amount: Option<f64>,
    transaction_type: Option<TransactionType>,
    is_reconciled: Option<bool>
}

impl TransactionBuilder {

    /**
     * assign a date to the transaction. 
     * If the provided date string is not in YYYY-MM-DD format, 
     * or cannot be parsed, the current date will be assigned.
    */
    pub fn set_date(&mut self, d: &str) -> &mut Self {
        self.date = if let Ok(naive_date) = NaiveDate::parse_from_str(d, transaction_date_format::FORMAT) {
            Some(naive_date)
        } else {
            Some(today())
        };

        self
    }

    pub fn set_check_number(&mut self, c: u32) -> &mut Self {
        self.check_number = Some(c);

        self
    }

    pub fn set_category(&mut self, c: &str) -> &mut Self {
        self.category = Some(c.to_string());

        self
    }

    pub fn set_vendor(&mut self, v: &str) -> &mut Self {
        self.vendor = Some(v.to_string());

        self
    }

    pub fn set_memo(&mut self, m: &str) -> &mut Self {
        self.memo = Some(m.to_string());

        self
    }

    /** set the amount exchanged in the transaction and its kind.
     * For example, if a positive value greater than 0.0 were given,
     * the transaction would be marked as a deposit.
     * 
     * If the amount is less than or equal to zero, it will be viewed
     * as a withdrawal.
     */
    pub fn set_amount_and_type(&mut self, a: f64) -> &mut Self {
        self.amount = Some(abs(a));

        self.transaction_type = if a > 0.0 {
            Some(TransactionType::Deposit)
        } else {
            Some(TransactionType::Withdrawal)
        };

        self
    }

    pub fn set_reconciled(&mut self, r: bool) -> &mut Self {
        self.is_reconciled = Some(r)
    }

    /**
     * create a transaction from the given information.
     * If no parameters were set by the respective setter methods,
     * default values will be provided for any and all without values.
     */
    pub fn build(&self) -> Transaction {
        Transaction { 
            date: self.date.unwrap_or(today()), 
            check_number: self.check_number, 
            category: self.category, 
            vendor: self.vendor.unwrap_or(String::default()), 
            memo: self.memo.unwrap_or(""), 
            amount: OrderedFloat::<f64>(self.amount.unwrap_or(0.0)), 
            transaction_type: self.transaction_type.unwrap_or(TransactionType::Withdrawal), 
            is_reconciled: self.is_reconciled.unwrap_or(false) 
        }
    }
}

// create module to custom the serialization and deserialization of dates.
/** 
 * module containing stuff to deal with serializing, deserializing, and verifying dates.
 * This module is only made public, to help ease verification of date format.
 */
pub mod transaction_date_format {
    use super::*;

    /// the format for the date that is expected.
    pub const FORMAT: &'static str = "%Y-%m-%d";

    /// serialize dates as strings. This is typically not used directly, as serde grabs it automatically.
    pub fn serialize<S>(date: &DateTime<Local>, serializer: S) -> Result<S::Ok, S::Error> where S: Serializer, {
        let date_string = format!("{}", date.format(&FORMAT));
        serializer.serialize_str(&date_string)
    }

    /// deserialize dates from strings. Like the serialize method, this is typically never used.
    pub fn deserialize<'de, D>(deserializer: D) -> Result<DateTime<Local>, D::Error> where D: Deserializer<'de>, {
        let date_string = String::deserialize(deserializer)?;
        let naive_date = NaiveDate::parse_from_str(&date_string, FORMAT).map_err(serde::de::Error::custom)?;
        let naive_datetime = naive_date.and_hms_opt(0, 0, 0).unwrap();

        let local_datetime = Local.from_local_datetime(&naive_datetime).unwrap();

        Ok(local_datetime)
    }

    /// verify a given string uses the appropriate date format.
    /* pub fn is_proper_format(s: &str) -> bool {
        let re = Regex::new(r"^\d{4}-\d{1,2}-\d{1,2}$").unwrap();

        re.is_match(s)
    } */
}

// create functions for use with setting default values.
fn default_float() -> OrderedFloat<f64> {
    OrderedFloat::<f64>(0.0)
}

fn default_reconciled() -> bool {
    false
}

fn is_default_reconciled(v: &bool) -> bool {
    *v == default_reconciled()
}

fn today() -> NaiveDate {
    Local::now().date_naive()
}