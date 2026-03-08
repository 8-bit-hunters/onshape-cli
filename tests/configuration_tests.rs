use std::path::PathBuf;
use std::process::Command;

#[test]
fn test_when_python_gets_valid_config_file() {
    // Given
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let python_script_path = manifest_dir.join("tests").join("python_validator");
    assert!(
        python_script_path.exists(),
        "Python validation script not fount at {:?}",
        python_script_path
    );
    let schema_path = manifest_dir.join("config.schema.json");
    assert!(
        schema_path.exists(),
        "`config.schema.json` not found at {:?}",
        schema_path
    );
    let config_path = manifest_dir
        .join("tests")
        .join("data")
        .join("valid_config.yaml");
    assert!(
        config_path.exists(),
        "Config file not found at {:?}",
        config_path
    );

    // When
    let output = Command::new(&python_script_path)
        .arg(&schema_path)
        .arg(&config_path)
        .output()
        .expect("Failed to execute Python validation script");

    // Then
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "Python script failed to validate.\nSTDOUT:\n{}\nSTDERR:\n{}",
        stdout,
        stderr
    )
}

#[test]
fn test_when_python_gets_invalid_config_file() {
    // Given
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let python_script_path = manifest_dir.join("tests").join("python_validator");
    assert!(
        python_script_path.exists(),
        "Python validation script not fount at {:?}",
        python_script_path
    );
    let schema_path = manifest_dir.join("config.schema.json");
    assert!(
        schema_path.exists(),
        "`config.schema.json` not found at {:?}",
        schema_path
    );
    let config_path = manifest_dir
        .join("tests")
        .join("data")
        .join("invalid_config.yaml");
    assert!(
        config_path.exists(),
        "Config file not found at {:?}",
        config_path
    );

    // When
    let output = Command::new(&python_script_path)
        .arg(&schema_path)
        .arg(&config_path)
        .output()
        .expect("Failed to execute Python validation script");

    // Then
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "Expected python script to fail, but it succeeded."
    );
    assert!(
        stderr.contains("Validation failed"),
        "Expected validation error message in stderr."
    )
}
