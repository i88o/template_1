
use clap::Parser;
use rcli::cli::{CsvOpts, Opts, SubCommands};
use std::fs;

#[test]
fn test_csv_command() {
    let temp_dir = tempfile::tempdir().unwrap();
    let input_file = temp_dir.path().join("input.csv");

    fs::write(&input_file, "name,age\nTom,18\n").unwrap();

    let args = vec![
        "rcli",
        "csv",
        "--input",
        input_file.to_str().unwrap(),
    ];

    let opts = Opts::try_parse_from(args).unwrap();

    match opts.cmd {
        SubCommands::Csv(csv) => {
            assert_eq!(csv.input, input_file.to_str().unwrap());
            assert_eq!(csv.output, Some("output.json".to_string()));
            assert_eq!(csv.delimiter, ',');
            assert!(csv.header);
        }
    }
}

#[test]
fn test_custom_arguments() {
    let temp_dir = tempfile::tempdir().unwrap();
    let input_file = temp_dir.path().join("input.csv");

    fs::write(&input_file, "name;age\nTom;18\n").unwrap();

    let args = vec![
        "rcli",
        "csv",
        "--input",
        input_file.to_str().unwrap(),
        "--output",
        "custom.json",
        "--delimiter",
        ";",
    ];

    let opts = Opts::try_parse_from(args).unwrap();

    match opts.cmd {
        SubCommands::Csv(csv) => {
            assert_eq!(csv.output, Some("custom.json".to_string()));
            assert_eq!(csv.delimiter, ';');
        }
    }
}

#[test]
fn test_missing_input_file() {
    let args = vec![
        "rcli",
        "csv",
        "--input",
        "not_exist.csv",
    ];

    let result = Opts::try_parse_from(args);

    assert!(result.is_err());
}

#[test]
fn test_missing_input_argument() {
    let args = vec!["rcli", "csv"];

    let result = Opts::try_parse_from(args);

    assert!(result.is_err());
}

#[test]
fn test_verify_csv_file_content() {
    let temp_dir = tempfile::tempdir().unwrap();
    let input_file = temp_dir.path().join("test.csv");

    fs::write(&input_file, "name,age\nAlice,20\n").unwrap();

    let content = fs::read_to_string(&input_file).unwrap();

    assert!(content.contains("Alice"));
    assert!(content.contains("age"));
}
