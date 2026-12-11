//! Ids are UUID v7 (decided 11 Dec): sortable by time, and safe to create on the
//! device while offline, so a queued change keeps its id when it reaches the database.

use uuid::Uuid;

pub fn new_id() -> Uuid {
    Uuid::now_v7()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_v7_and_ordered() {
        let a = new_id();
        let b = new_id();
        assert_eq!(a.get_version_num(), 7);
        assert!(a < b);
    }
}
