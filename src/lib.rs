//! bcheck provides the ability to read bcheck files generated from the application BCheckbook
//! When using this crate in conjunction with serde_json in your own project, it is also possible to generate the files too, though I am hoping to find a way to extend Vector, so that it can all be done via this crate.
//! # Quick Start
//! The easiest way to get things working, after adding the crate as a dependency would be like this:
//! 
//! ```
//! use bcheck::{ Record, Transaction, TransactionType };
//! 
//! fn main() {
//!     if let Ok(records) = Record::from_file("/Users/bob/Docuents/transactions.bcheck") {
//!         for record in records {
//!             println!("{}", record.transaction.vendor)
//!         }
//!     }
//! }
//! ```
//! 
//! The above code will attempt to load a file, according the Mac OS file structure, and print out the vendor field of each record.
mod transaction_type;
mod transaction;
mod record;
mod save_vec;
mod transaction_type_parse_error;

pub use crate::transaction::Transaction as Transaction;
pub use crate::transaction_type::TransactionType as TransactionType;
pub use crate::record::Record as Record;
pub use crate::save_vec::Save as Save;

#[cfg(test)]
mod tests {
    use crate::record::Record;
    use crate::transaction::Transaction;
    use crate::transaction_type::TransactionType;
    use pretty_assertions::{assert_eq};
    use crate::save_vec::Save;
    use std::str::FromStr;

    use serde_json;

    #[test]
    fn create_record_with_category() {
        let transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_check_number(1260)
        .set_category("Opening Balance")
        .set_vendor("Sam Hill Credit Union")
        .set_memo("Open Account")
        .set_amount_and_type(500.0)
        .build();

        let record = Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction);

        let expected_category = String::from("Opening Balance");

        if let Some(category) = record.transaction.category {
            assert_eq!(category, expected_category)
        }
    }

    #[test]
    fn serialize_record_containing_category() {
        let transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_check_number(1260)
        .set_category("Opening Balance")
        .set_vendor("Sam Hill Credit Union")
        .set_memo("Open Account")
        .set_amount_and_type(500.0)
        .build();

        let record = Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction);

        let expected_string = "{\n  \"id\": \"FF04C3DC-F0FE-472E-8737-0F4034C049F0\",\n  \"transaction\": {\n    \"date\": \"2021-07-08\",\n    \"check_number\": 1260,\n    \"category\": \"Opening Balance\",\n    \"vendor\": \"Sam Hill Credit Union\",\n    \"memo\": \"Open Account\",\n    \"amount\": 500.0,\n    \"type\": \"deposit\"\n  }\n}";

        if let Ok(json) = serde_json::to_string_pretty(&record) {
            assert_eq!(json, expected_string)
        }
    }

    #[test]
    fn deserialize_record_containing_category() {
        let transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_check_number(1260)
        .set_category("Opening Balance")
        .set_vendor("Sam Hill Credit Union")
        .set_memo("Open Account")
        .set_amount_and_type(500.0)
        .build();

        let expected_record = Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction);

        let string = "{\n  \"id\": \"FF04C3DC-F0FE-472E-8737-0F4034C049F0\",\n  \"transaction\": {\n    \"date\": \"2021-07-08\",\n    \"check_number\": 1260,\n    \"category\": \"Opening Balance\",\n    \"vendor\": \"Sam Hill Credit Union\",\n    \"memo\": \"Open Account\",\n    \"amount\": 500.0,\n    \"type\": \"deposit\"\n  }\n}";

        if let Ok(record) = serde_json::from_str::<Record>(string) {
            assert_eq!(record, expected_record)
        }
    }

    #[test]
    fn serialize_record() {
        let transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_check_number(1260)
        .set_vendor("Sam Hill Credit Union")
        .set_memo("Open Account")
        .set_amount_and_type(500.0)
        .build();

        let record = Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction);

        let expected_string = "{\n  \"id\": \"FF04C3DC-F0FE-472E-8737-0F4034C049F0\",\n  \"transaction\": {\n    \"date\": \"2021-07-08\",\n    \"check_number\": 1260,\n    \"vendor\": \"Sam Hill Credit Union\",\n    \"memo\": \"Open Account\",\n    \"amount\": 500.0,\n    \"type\": \"deposit\"\n  }\n}";

        if let Ok(json) = serde_json::to_string_pretty(&record) {
            assert_eq!(json, expected_string)
        }
    }

    #[test]
    fn deserialize_records() {
        let expected_records: Vec<Record> = vec![
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_check_number(1260)
                .set_vendor("Sam Hill Credit Union")
                .set_memo("Open Account")
                .set_amount_and_type(500.0)
                .build();

                Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Fake Street Electronics")
                .set_memo("Head set")
                .set_amount_and_type(-200.0)
                .build();

                Record::from("1422CBC6-7B0B-4584-B7AB-35167CC5647B", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Velociraptor Entertainment")
                .set_amount_and_type(50_000.0)
                .build();

                Record::from("BB22187E-0BD3-41E8-B3D8-8136BD700865", transaction)
            }
        ];

        let json = r#"
        [
            {
                "id" : "FF04C3DC-F0FE-472E-8737-0F4034C049F0",
                "transaction" : {
                    "amount" : 500,
                    "vendor" : "Sam Hill Credit Union",
                    "memo" : "Open Account",
                    "check_number" : 1260,
                    "type" : "deposit",
                    "date" : "2021-07-08"
                }
            },
            {
                "id" : "1422CBC6-7B0B-4584-B7AB-35167CC5647B",
                "transaction" : {
                    "amount" : 200,
                    "vendor" : "Fake Street Electronics",
                    "memo" : "Head set",
                    "type" : "withdrawal",
                    "date" : "2021-07-08"
                }
            },
            {
                "id" : "BB22187E-0BD3-41E8-B3D8-8136BD700865",
                "transaction" : {
                    "amount" : 50000,
                    "vendor" : "Velociraptor Entertainment",
                    "type" : "deposit",
                    "date" : "2021-07-08"
                }
            }
        ]
        "#;

        if let Ok(decoded_records) = serde_json::from_str::<Vec<Record>>(json) {
            assert_eq!(decoded_records, expected_records)
        }
    }

    #[test]
    fn parse_deposit_type_from_string() {
        assert_eq!(TransactionType::from_str("deposit").unwrap(), TransactionType::Deposit)
    }

    #[test]
    fn parse_withdrawal_type_from_string() {
        assert_eq!(TransactionType::from_str("withdrawal").unwrap(), TransactionType::Withdrawal)
    }

    #[test]
    fn parse_type_from_string_errors_out() {
        assert!(TransactionType::from_str("boo").is_err())
    }

    #[test]
    fn deposit_transaction_to_string() {
        let expected_string = String::from("2021-07-08\t1260\tY\tOpening Balance\tSam Hill Credit Union\tOpen Account\t500.00\t");

        let transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_check_number(1260)
        .set_category("Opening Balance")
        .set_vendor("Sam Hill Credit Union")
        .set_memo("Open Account")
        .set_amount_and_type(500.0)
        .set_is_reconciled(true)
        .build();

        assert_eq!(transaction.to_string(), expected_string)
    }

    #[test]
    fn withdrawal_transaction_to_string() {
        let expected_string = "2021-07-08\t\tN\tGifts\tFake Street Electronics\tHead set\t\t200.00";
        let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_category("Gifts")
                .set_vendor("Fake Street Electronics")
                .set_memo("Head set")
                .set_amount_and_type(-200.0)
                .build();

        assert_eq!(transaction.to_string(), expected_string)
    }

    #[test]
    fn record_to_string() {
        let expected_string = "FF04C3DC-F0FE-472E-8737-0F4034C049F0\t2021-07-08\t1260\tY\tOpening Balance\tSam Hill Credit Union\tOpen Account\t500.00\t";
        let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_check_number(1260)
                .set_category("Opening Balance")
                .set_vendor("Sam Hill Credit Union")
                .set_memo("Open Account")
                .set_amount_and_type(500.0)
                .set_is_reconciled(true)
                .build();

        let record = Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction);

        assert_eq!(record.to_string(), expected_string)
    }

    #[test]
    fn deposit_transaction_from_string() {
        let transaction_string = "2021-07-08\t1260\tY\tOpening Balance\tSam Hill Credit Union\tOpen Account\t500.00\t";

        let expected_transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_check_number(1260)
        .set_category("Opening Balance")
        .set_vendor("Sam Hill Credit Union")
        .set_memo("Open Account")
        .set_amount_and_type(500.0)
        .set_is_reconciled(true)
        .build();

        assert_eq!(Transaction::from_string(transaction_string), expected_transaction)
    }

    #[test]
    fn withdrawal_transaction_from_string() {
        let transaction_string = "2021-07-08\t\tN\tGifts\tFake Street Electronics\tHead set\t\t200.00";
        let expected_transaction = Transaction::builder()
        .set_date("2021-07-08")
        .set_category("Gifts")
        .set_vendor("Fake Street Electronics")
        .set_memo("Head set")
        .set_amount_and_type(-200.0)
        .build();

        assert_eq!(Transaction::from_string(transaction_string), expected_transaction)
    }

    #[test]
    fn record_from_string() {
        let transaction_string = "FF04C3DC-F0FE-472E-8737-0F4034C049F0\t2021-07-08\t1260\tY\tOpening Balance\tSam Hill Credit Union\tOpen Account\t500.00\t";
        let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_check_number(1260)
                .set_vendor("Sam Hill Credit Union")
                .set_memo("Open Account")
                .set_amount_and_type(500.0)
                .build();

        let expected_record = Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction);

        assert_eq!(Record::from_string(transaction_string), expected_record)
    }

    #[test]
    fn save_data() {
        let records: Vec<Record> = vec![
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_check_number(1260)
                .set_vendor("Sam Hill Credit Union")
                .set_memo("Open Account")
                .set_amount_and_type(500.0)
                .build();

                Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Fake Street Electronics")
                .set_memo("Head set")
                .set_amount_and_type(-200.0)
                .build();

                Record::from("1422CBC6-7B0B-4584-B7AB-35167CC5647B", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Velociraptor Entertainment")
                .set_amount_and_type(50_000.0)
                .build();

                Record::from("BB22187E-0BD3-41E8-B3D8-8136BD700865", transaction)
            }
        ];

        assert!(!records.save("test.bcheck").is_err())
    }

    #[test]
    fn save_tsv_data() {
        let records: Vec<Record> = vec![
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_check_number(1260)
                .set_vendor("Sam Hill Credit Union")
                .set_memo("Open Account")
                .set_amount_and_type(500.0)
                .build();

                Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Fake Street Electronics")
                .set_memo("Head set")
                .set_amount_and_type(-200.0)
                .build();

                Record::from("1422CBC6-7B0B-4584-B7AB-35167CC5647B", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Velociraptor Entertainment")
                .set_amount_and_type(50_000.0)
                .build();

                Record::from("BB22187E-0BD3-41E8-B3D8-8136BD700865", transaction)
            }
        ];

        assert!(!records.save_tsv("test.tsv").is_err())
    }

    #[test]
    fn load_records_from_tsv() {
        let expected_records: Vec<Record> = vec![
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_check_number(1260)
                .set_vendor("Sam Hill Credit Union")
                .set_memo("Open Account")
                .set_amount_and_type(500.0)
                .build();

                Record::from("FF04C3DC-F0FE-472E-8737-0F4034C049F0", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Fake Street Electronics")
                .set_memo("Head set")
                .set_amount_and_type(-200.0)
                .build();

                Record::from("1422CBC6-7B0B-4584-B7AB-35167CC5647B", transaction)
            },
            {
                let transaction = Transaction::builder()
                .set_date("2021-07-08")
                .set_vendor("Velociraptor Entertainment")
                .set_amount_and_type(50_000.0)
                .build();

                Record::from("BB22187E-0BD3-41E8-B3D8-8136BD700865", transaction)
            }
        ];

        let records = Record::from_tsv_file("test.tsv").unwrap();

        assert_eq!(records, expected_records)
    }
}
