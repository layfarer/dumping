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

#[test]
fn test_get_variable_from_parent() {
    let mut parent = Environment::new();
    parent.values.insert(
        String::from("somevar"),
        Value::String(String::from("parent")),
    );
    let child = Environment::new_with_parent(parent);
    assert_eq!(
        child.get("somevar"),
        Ok(Value::String(String::from("parent")))
    );
}

#[test]
fn test_get_variable_from_parent_shadow() {
    let mut parent = Environment::new();
    parent.values.insert(
        String::from("somevar"),
        Value::String(String::from("parent")),
    );
    let mut child = Environment::new_with_parent(parent);
    child.values.insert(
        String::from("somevar"),
        Value::String(String::from("child")),
    );
    assert_eq!(
        child.get("somevar"),
        Ok(Value::String(String::from("child")))
    );
}

#[test]
fn test_get_variable_from_grandparent() {
    let mut grandparent = Environment::new();
    grandparent.values.insert(
        String::from("somevar"),
        Value::String(String::from("grandparent")),
    );
    let parent = Environment::new_with_parent(grandparent);
    let child = Environment::new_with_parent(parent);
    assert_eq!(
        child.get("somevar"),
        Ok(Value::String(String::from("grandparent")))
    );
}

#[test]
fn test_get_variable_from_grandparent_shadow() {
    let mut grandparent = Environment::new();
    grandparent.values.insert(
        String::from("somevar"),
        Value::String(String::from("grandparent")),
    );
    let mut parent = Environment::new_with_parent(grandparent);
    parent.values.insert(
        String::from("somevar"),
        Value::String(String::from("parent")),
    );
    let child = Environment::new_with_parent(parent);
    assert_eq!(
        child.get("somevar"),
        Ok(Value::String(String::from("parent")))
    );
}

#[test]
fn test_get_error_with_hierarchy() {
    let parent = Environment::new();
    let child = Environment::new_with_parent(parent);
    assert_eq!(
        child.get("somevar"),
        Err(EnvironmentError {
            message: String::from("Undefined variable: somevar"),
        })
    );
}

#[test]
fn test_assign_error_with_hierarchy() {
    let parent = Environment::new();
    let mut child = Environment::new_with_parent(parent);
    assert_eq!(
        child.assign("somevar", Value::Boolean(true)),
        Err(EnvironmentError {
            message: String::from("Undefined variable: somevar"),
        })
    );
}

#[test]
fn test_restore_parent() {
    let mut parent = Environment::new();
    parent
        .values
        .insert(String::from("somevar"), Value::Boolean(true));
    let mut child = Environment::new_with_parent(parent);
    child
        .values
        .insert(String::from("childvar"), Value::Boolean(false));
    let parent = child.restore_parent().unwrap();
    assert_eq!(parent.values.get("somevar"), Some(&Value::Boolean(true)));
    assert_eq!(parent.values.get("childvar"), None);
}

#[test]
fn test_restore_parent_no_parent() {
    let environment = Environment::new();
    assert!(environment.restore_parent().is_none());
}
