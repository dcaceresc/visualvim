use super::{Points, Value};
use std::collections::BTreeMap;

// DAP returns one breakpoint per requested line, in request order. Later
// changes identify that same request by adapter ID, even after relocation.
#[derive(Default)]
pub(super) struct Bindings {
    requests: BTreeMap<u64, (String, Vec<u64>)>,
    ids: BTreeMap<i64, (String, u64)>,
    verified: Points,
}

impl Bindings {
    pub fn request(&mut self, seq: u64, file: String, lines: Vec<u64>) {
        self.requests.retain(|_, (name, _)| *name != file);
        self.ids.retain(|_, (name, _)| *name != file);
        self.verified.remove(&file);
        self.requests.insert(seq, (file, lines));
    }

    pub fn update(&mut self, msg: &Value) -> Option<Points> {
        let body = &msg["body"];
        if msg["command"] == "setBreakpoints" {
            let (file, lines) = self.requests.remove(&msg["request_seq"].as_u64()?)?;
            if let Some(items) = body["breakpoints"].as_array() {
                for (line, item) in lines.into_iter().zip(items) {
                    if let Some(id) = item["id"].as_i64() {
                        self.ids.insert(id, (file.clone(), line));
                    }
                    if item["verified"] == true {
                        self.verified.entry(file.clone()).or_default().push(line);
                    }
                }
            }
        } else if msg["event"] == "breakpoint" {
            let item = &body["breakpoint"];
            let id = item["id"].as_i64()?;
            let (file, line) = self.ids.get(&id)?.clone();
            let lines = self.verified.entry(file).or_default();
            lines.retain(|n| *n != line);
            if body["reason"] == "removed" {
                self.ids.remove(&id);
            } else if item["verified"] == true {
                lines.push(line);
            }
        } else {
            return None;
        }
        Some(self.verified.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json_lenient::json;
    #[test]
    fn tracks_pending_verified_and_removed_marks_by_id() {
        let mut b = Bindings::default();
        b.request(1, "file.cs".into(), vec![3, 5]);
        let result = b
            .update(
                &json!({"command":"setBreakpoints","request_seq":1,"body":{"breakpoints":[
                    {"id":9,"verified":false},{"id":10,"verified":true,"line":6}
                ]}}),
            )
            .unwrap();
        assert_eq!(result["file.cs"], [5]);
        let change = json!({"event":"breakpoint","body":{"reason":"changed","breakpoint":{"id":9,"verified":true}}});
        assert_eq!(b.update(&change).unwrap()["file.cs"], [5, 3]);
        let removed =
            json!({"event":"breakpoint","body":{"reason":"removed","breakpoint":{"id":9}}});
        assert_eq!(b.update(&removed).unwrap()["file.cs"], [5]);
        assert!(b.update(&change).is_none());
    }
    #[test]
    fn stale_response_cannot_verify_replaced_lines() {
        let mut b = Bindings::default();
        b.request(1, "a".into(), vec![1]);
        b.request(2, "a".into(), vec![]);
        assert!(b.update(&json!({"command":"setBreakpoints","request_seq":1,"body":{"breakpoints":[{"verified":true}]}})).is_none());
    }
}
