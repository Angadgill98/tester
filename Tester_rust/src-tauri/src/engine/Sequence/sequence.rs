
use rusqlite::{params_from_iter, Connection};
use std::{collections::HashMap, error::Error};

use crate::engine::Action;

pub struct SequenceObj;

impl SequenceObj {
    pub fn new_sequence_obj() -> Self {
        Self
    }
}

pub struct Sequence {
    pub sequence_id: String,
    pub app_id: String,
    pub sequence_name: String,
    pub actions: Vec<Action::action::Action>,
    pub root_sequences: HashMap<String, String>,
    pub sub_sequences: HashMap<String, SubSequence>,
    pub next: Option<String>,
}

pub struct SubSequence {
    pub sub_id: String,
    pub name: String,
    pub order: String,
    pub actions: Vec<String>,
    pub next: String,
}

pub struct SequenceRepo {
    pub sequence_id: String,
    pub app_id: String,
    pub sequence_name: String,
    pub actions: Vec<String>,
    pub root_sequences: Vec<String>,
    pub sub_sequences: Vec<String>,
    pub next: Option<String>,
}

impl SequenceObj {
    pub fn create_sequence(&self, db: &Connection, sequence_name: &str, app_id: &str, sub_sequences: &[String], next: Option<&str>) -> Result<SequenceRepo, Box<dyn Error>> {
        let sequence = SequenceRepo {
            sequence_id: uuid::Uuid::new_v4().to_string(),
            app_id: app_id.to_string(),
            sequence_name: sequence_name.to_string(),
            actions: Vec::new(),
            root_sequences: Vec::new(),
            sub_sequences: sub_sequences.to_vec(),
            next: next.map(String::from),
        };

        let actions = serde_json::to_string(&sequence.actions)?;
        let root_sequences = serde_json::to_string(&sequence.root_sequences)?;
        let sub_sequences = serde_json::to_string(&sequence.sub_sequences)?;

        let query = "
            INSERT INTO sequences (
                sequence_id, app_id, sequence_name,
                actions, root_sequences, sub_sequences, next
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ";

        db.execute(query, (
            &sequence.sequence_id,
            &sequence.app_id,
            &sequence.sequence_name,
            actions,
            root_sequences,
            sub_sequences,
            &sequence.next,
        ))?;

        Ok(sequence)
    }

    pub fn create_temporary_sequence(sequence_name: &str, app_id: &str, sub_sequences: &[String], next: Option<&str>) -> SequenceRepo {
        SequenceRepo {
            sequence_id: String::new(),
            app_id: app_id.to_string(),
            sequence_name: sequence_name.to_string(),
            actions: Vec::new(),
            root_sequences: Vec::new(),
            sub_sequences: sub_sequences.to_vec(),
            next: next.map(String::from),
        }
    }

    pub fn get_sequence(&self, db: &Connection, sequence_id: &str) -> Result<SequenceRepo, Box<dyn Error>> {
        let query = "
            SELECT sequence_id, app_id, sequence_name,
                   actions, root_sequences, sub_sequences, next
            FROM sequences
            WHERE sequence_id = ?1
        ";

        let sequence = db.query_row(query, [sequence_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        })?;

        Ok(SequenceRepo {
            sequence_id: sequence.0,
            app_id: sequence.1,
            sequence_name: sequence.2,
            actions: serde_json::from_str(&sequence.3)?,
            root_sequences: serde_json::from_str(&sequence.4)?,
            sub_sequences: serde_json::from_str(&sequence.5)?,
            next: sequence.6,
        })
    }

    pub fn get_sequences(&self, db: &Connection, sequence_ids: Vec<String>) -> Result<Vec<SequenceRepo>, Box<dyn Error>> {
        if sequence_ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders = (1..=sequence_ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");

        let query = format!(
            "SELECT sequence_id, app_id, sequence_name,
                    actions, root_sequences, sub_sequences, next
             FROM sequences
             WHERE sequence_id IN ({})",
            placeholders
        );

        let mut stmt = db.prepare(&query)?;

        let rows = stmt.query_map(params_from_iter(sequence_ids.iter()), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        })?;

        let mut sequences = Vec::new();

        for row in rows {
            let (sequence_id, app_id, sequence_name, actions_json, root_sequences_json, sub_sequences_json, next) = row?;

            sequences.push(SequenceRepo {
                sequence_id,
                app_id,
                sequence_name,
                actions: serde_json::from_str(&actions_json)?,
                root_sequences: serde_json::from_str(&root_sequences_json)?,
                sub_sequences: serde_json::from_str(&sub_sequences_json)?,
                next,
            });
        }

        Ok(sequences)
    }

    pub fn update_sequence(&self, db: &Connection, sequence_id: &str, sequence_name: &str, actions: &[String], root_sequences: &[String], sub_sequences: &[String], next: Option<&str>) -> Result<(), Box<dyn Error>> {
        let actions_json = serde_json::to_string(actions)?;
        let root_sequences_json = serde_json::to_string(root_sequences)?;
        let sub_sequences_json = serde_json::to_string(sub_sequences)?;

        let query = "
            UPDATE sequences
            SET sequence_name = ?1,
                actions = ?2,
                root_sequences = ?3,
                sub_sequences = ?4,
                next = ?5
            WHERE sequence_id = ?6
        ";

        db.execute(query, (
            sequence_name,
            actions_json,
            root_sequences_json,
            sub_sequences_json,
            next,
            sequence_id,
        ))?;

        Ok(())
    }

    pub fn delete_sequence(&self, db: &Connection, sequence_id: &str) -> Result<(), Box<dyn Error>> {
        let query = "DELETE FROM sequences WHERE sequence_id = ?1";

        db.execute(query, [sequence_id])?;

        Ok(())
    }
}

pub struct SubSequenceRepo {
    pub sub_id: String,
    pub name: String,
    pub order: String,
    pub actions: Vec<String>,
    pub next: String,
}

impl SequenceObj {
    pub fn create_sub_sequence(&self, db: &Connection, name: &str, order: &str, actions: &[String], next: &str) -> Result<SubSequenceRepo, Box<dyn Error>> {
        let sub_sequence = SubSequenceRepo {
            sub_id: uuid::Uuid::new_v4().to_string(),
            name: name.to_string(),
            order: order.to_string(),
            actions: actions.to_vec(),
            next: next.to_string(),
        };

        let actions_json = serde_json::to_string(&sub_sequence.actions)?;

        let query = "
            INSERT INTO sub_sequences (
                sub_id, name, \"order\", actions, next
            )
            VALUES (?1, ?2, ?3, ?4, ?5)
        ";

        db.execute(query, (
            &sub_sequence.sub_id,
            &sub_sequence.name,
            &sub_sequence.order,
            actions_json,
            &sub_sequence.next,
        ))?;

        Ok(sub_sequence)
    }

    pub fn create_temporary_sub_sequence(name: &str, order: &str, actions: &[String], next: &str) -> SubSequenceRepo {
        SubSequenceRepo {
            sub_id: String::new(),
            name: name.to_string(),
            order: order.to_string(),
            actions: actions.to_vec(),
            next: next.to_string(),
        }
    }

    pub fn get_sub_sequence(&self, db: &Connection, sub_id: &str) -> Result<SubSequenceRepo, Box<dyn Error>> {
        let query = "
            SELECT sub_id, name, \"order\", actions, next
            FROM sub_sequences
            WHERE sub_id = ?1
        ";

        let sub_sequence = db.query_row(query, [sub_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;

        Ok(SubSequenceRepo {
            sub_id: sub_sequence.0,
            name: sub_sequence.1,
            order: sub_sequence.2,
            actions: serde_json::from_str(&sub_sequence.3)?,
            next: sub_sequence.4,
        })
    }

    pub fn get_sub_sequences(&self, db: &Connection, sub_ids: Vec<String>) -> Result<Vec<SubSequenceRepo>, Box<dyn Error>> {
        if sub_ids.is_empty() {
            return Ok(Vec::new());
        }

        let placeholders = (1..=sub_ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");

        let query = format!(
            "SELECT sub_id, name, \"order\", actions, next
             FROM sub_sequences
             WHERE sub_id IN ({})",
            placeholders
        );

        let mut stmt = db.prepare(&query)?;

        let rows = stmt.query_map(params_from_iter(sub_ids.iter()), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;

        let mut sub_sequences = Vec::new();

        for row in rows {
            let (sub_id, name, order, actions_json, next) = row?;

            sub_sequences.push(SubSequenceRepo {
                sub_id,
                name,
                order,
                actions: serde_json::from_str(&actions_json)?,
                next,
            });
        }

        Ok(sub_sequences)
    }

    pub fn update_sub_sequence(&self, db: &Connection, sub_id: &str, name: &str, order: &str, actions: &[String], next: &str) -> Result<(), Box<dyn Error>> {
        let actions_json = serde_json::to_string(actions)?;

        let query = "
            UPDATE sub_sequences
            SET name = ?1,
                \"order\" = ?2,
                actions = ?3,
                next = ?4
            WHERE sub_id = ?5
        ";

        db.execute(query, (
            name,
            order,
            actions_json,
            next,
            sub_id,
        ))?;

        Ok(())
    }

    pub fn delete_sub_sequence(&self, db: &Connection, sub_id: &str) -> Result<(), Box<dyn Error>> {
        let query = "DELETE FROM sub_sequences WHERE sub_id = ?1";

        db.execute(query, [sub_id])?;

        Ok(())
    }
}