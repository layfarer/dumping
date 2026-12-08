use super::*;

#[test]
fn test_new() {
    let environment = Environment::new();
    assert_eq!(environment.values.len(), 0)
}

#[test]
fn test_get_error() {
    let environment = Environment::new();
    assert_eq!(
        environment.get("somevar"),
        Err(EnvironmentError {
            message: String::from("Undefined variable: somevar"),
        })
    );
}

#[test]
fn test_get_variable() {
    let mut environment = Environment::new();
    environment
        .values
        .insert(String::from("somevar"), Value::Boolean(true));
    assert_eq!(environment.get("somevar"), Ok(Value::Boolean(true)));
}

#[test]
fn test_define_non_existing_variable() {
    let mut environment = Environment::new();
    environment.define(String::from("somevar"), Value::Boolean(true));
    assert_eq!(
        environment.values.get("somevar"),
        Some(&Value::Boolean(true))
    );
}

#[test]
fn test_define_existing_variable() {
    let mut environment = Environment::new();
    environment
        .values
        .insert(String::from("somevar"), Value::Boolean(false));
    environment.define(String::from("somevar"), Value::Boolean(true));
    assert_eq!(
        environment.values.get("somevar"),
        Some(&Value::Boolean(true))
    );
}

#[test]
fn test_assign_variable() {
    let mut environment = Environment::new();
    environment
        .values
        .insert(String::from("somevar"), Value::Boolean(true));
    assert_eq!(environment.assign("somevar", Value::Number(42.0)), Ok(()));
    assert_eq!(
        environment.values.get("somevar"),
        Some(&Value::Number(42.0))
    );
}

#[test]
fn test_assign_error() {
    let mut environment = Environment::new();
    assert_eq!(
        environment.assign("somevar", Value::Boolean(true)),
        Err(EnvironmentError {
            message: String::from("Undefined variable: somevar"),
        })
    );
    assert_eq!(environment.values.get("somevar"), None);
}
