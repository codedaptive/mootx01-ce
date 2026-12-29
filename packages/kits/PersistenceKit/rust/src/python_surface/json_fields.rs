use crate::{StorageError, StorageResult};
use serde_json::{Map, Number, Value};

pub(crate) struct JsonFields<'a> {
    map: &'a Map<String, Value>,
    path: String,
}

impl<'a> JsonFields<'a> {
    pub(crate) fn refuse(path: &str, detail: &str) -> StorageError {
        let detail = if path.is_empty() { detail.to_owned() } else { format!("{path}: {detail}") };
        StorageError::InvalidQuery { detail }
    }

    pub(crate) fn number<'v>(value: &'v Value, path: &str) -> StorageResult<&'v Number> {
        match value {
            Value::Number(number) => Ok(number),
            Value::Bool(_) => Err(Self::refuse(path, "booleans are bitmap integers: use 0 or 1")),
            _ => Err(Self::refuse(path, "expected a number")),
        }
    }

    pub(crate) fn integer_of(value: &Value, path: &str) -> StorageResult<i64> {
        Self::number(value, path)?.as_i64().ok_or_else(|| Self::refuse(path, "expected an integer in i64 range"))
    }

    pub(crate) fn flag_of(value: &Value, path: &str) -> StorageResult<bool> {
        match Self::number(value, path)?.as_i64() {
            Some(0) => Ok(false),
            Some(1) => Ok(true),
            _ => Err(Self::refuse(path, "expected 0 or 1")),
        }
    }

    pub(crate) fn string_of(value: &Value, path: &str) -> StorageResult<String> {
        value.as_str().map(str::to_owned).ok_or_else(|| Self::refuse(path, "expected a string"))
    }

    pub(crate) fn strings_of(value: &Value, path: &str) -> StorageResult<Vec<String>> {
        Self::list_of(value, path, Self::string_of)
    }

    pub(crate) fn list_of<T>(
        value: &Value,
        path: &str,
        decode: fn(&Value, &str) -> StorageResult<T>,
    ) -> StorageResult<Vec<T>> {
        let items = value.as_array().ok_or_else(|| Self::refuse(path, "expected an array"))?;
        items.iter().enumerate().map(|(index, item)| decode(item, &format!("{path}[{index}]"))).collect()
    }

    pub(crate) fn object(value: &'a Value, path: &str) -> StorageResult<Self> {
        let map = value.as_object().ok_or_else(|| Self::refuse(path, "expected an object"))?;
        Ok(JsonFields { map, path: path.to_owned() })
    }

    pub(crate) fn only(&self, keys: &[&str]) -> StorageResult<()> {
        match self.map.keys().find(|key| !keys.contains(&key.as_str())) {
            Some(key) => Err(Self::refuse(&self.key_path(key), "unknown key")),
            None => Ok(()),
        }
    }

    pub(crate) fn sole_key(&self) -> StorageResult<&'a str> {
        let mut keys = self.map.keys();
        match (keys.next(), keys.next()) {
            (Some(key), None) => Ok(key.as_str()),
            _ => Err(Self::refuse(&self.path, "expected an object with exactly one key")),
        }
    }

    pub(crate) fn key_path(&self, key: &str) -> String {
        if self.path.is_empty() { key.to_owned() } else { format!("{}.{key}", self.path) }
    }

    pub(crate) fn optional(&self, key: &str) -> Option<&'a Value> {
        self.map.get(key)
    }

    pub(crate) fn required(&self, key: &str) -> StorageResult<&'a Value> {
        self.map.get(key).ok_or_else(|| Self::refuse(&self.key_path(key), "missing"))
    }

    pub(crate) fn string(&self, key: &str) -> StorageResult<String> {
        Self::string_of(self.required(key)?, &self.key_path(key))
    }

    pub(crate) fn optional_string(&self, key: &str) -> StorageResult<Option<String>> {
        self.optional(key).map(|value| Self::string_of(value, &self.key_path(key))).transpose()
    }

    pub(crate) fn integer(&self, key: &str) -> StorageResult<i64> {
        Self::integer_of(self.required(key)?, &self.key_path(key))
    }

    pub(crate) fn version(&self, key: &str) -> StorageResult<i32> {
        i32::try_from(self.integer(key)?).map_err(|_| Self::refuse(&self.key_path(key), "expected an integer in i32 range"))
    }

    pub(crate) fn flag(&self, key: &str) -> StorageResult<bool> {
        self.optional(key).map_or(Ok(false), |value| Self::flag_of(value, &self.key_path(key)))
    }

    pub(crate) fn strings(&self, key: &str) -> StorageResult<Vec<String>> {
        Self::strings_of(self.required(key)?, &self.key_path(key))
    }

    pub(crate) fn list<T>(&self, key: &str, decode: fn(&Value, &str) -> StorageResult<T>) -> StorageResult<Vec<T>> {
        Self::list_of(self.required(key)?, &self.key_path(key), decode)
    }

    pub(crate) fn optional_list<T>(
        &self,
        key: &str,
        decode: fn(&Value, &str) -> StorageResult<T>,
    ) -> StorageResult<Vec<T>> {
        self.optional(key).map_or(Ok(Vec::new()), |value| Self::list_of(value, &self.key_path(key), decode))
    }
}
