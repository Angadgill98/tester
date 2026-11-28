use rusqlite::{Connection, params_from_iter};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, error::Error};


pub struct SequenceObj;

impl SequenceObj {
    pub fn new_sequence_obj() -> Self {
        Self
    }
}

#[derive(Serialize, Deserialize)]
pub struct Sequence {
    pub sequence_id: String,
    pub app_id: String,
    pub sequence_name: String,
    pub actions: Vec<String>,
    pub root_sequences: HashMap<String, String>,
    pub sub_sequences: HashMap<String, SubSequence>,
    pub next: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct SubSequence {
    pub sub_id: String,
    pub name: String,
    pub order: String,
    pub actions: Vec<String>,
    pub next: String,
}

impl SequenceObj {
    pub fn create_sequence(&self,db: &Connection,sequence_name: &str,app_id: &str,sub_sequences: HashMap<String, SubSequence>,next: Option<&str>,) -> Result<String, Box<dyn Error>> {
        let sequence_id = uuid::Uuid::new_v4().to_string();

        let actions = serde_json::to_string(&Vec::<String>::new())?;
        let root_sequences = serde_json::to_string(&HashMap::<String, String>::new())?;
        let sub_sequences_json = serde_json::to_string(&sub_sequences)?;

        let query = "
            INSERT INTO sequences (
                sequence_id, app_id, sequence_name,
                actions, root_sequences, sub_sequences, next
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        ";

        db.execute(
            query,
            (
                &sequence_id,
                app_id,
                sequence_name,
                actions,
                root_sequences,
                sub_sequences_json,
                next,
            ),
        )?;

        Ok(sequence_id)
    }

    // pub fn create_temporary_sequence(
    //     sequence_name: &str,
    //     app_id: &str,
    //     sub_sequences: &[String],
    //     next: Option<&str>,
    // ) -> Sequence {
    //     Sequence {
    //         sequence_id: String::new(),
    //         app_id: app_id.to_string(),
    //         sequence_name: sequence_name.to_string(),
    //         actions: Vec::new(),
    //         root_sequences: Vec::new(),
    //         sub_sequences: sub_sequences.to_vec(),
    //         next: next.map(String::from),
    //     }
    // }

    pub fn get_sequence(&self,db: &Connection,sequence_id: &str,) -> Result<Sequence, Box<dyn Error>> {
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

        Ok(Sequence {
            sequence_id: sequence.0,
            app_id: sequence.1,
            sequence_name: sequence.2,
            actions: serde_json::from_str(&sequence.3)?,
            root_sequences: serde_json::from_str(&sequence.4)?,
            sub_sequences: serde_json::from_str(&sequence.5)?,
            next: sequence.6,
        })
    }

    pub fn get_sequences(&self,db: &Connection,sequence_ids: Vec<String>,) -> Result<Vec<Sequence>, Box<dyn Error>> {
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
            let (
                sequence_id,
                app_id,
                sequence_name,
                actions_json,
                root_sequences_json,
                sub_sequences_json,
                next,
            ) = row?;

            sequences.push(Sequence {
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

    pub fn get_sequence_chain(&self, db: &Connection, sequence_id: &String) -> Result<Vec<Sequence>, Box<dyn std::error::Error>> {
        let mut stmt = db.prepare(
            r#"
            WITH RECURSIVE sequence_chain AS (
                SELECT *
                FROM sequence
                WHERE sequence_id = ?1
    
                UNION ALL
    
                SELECT s.*
                FROM sequence s
                INNER JOIN sequence_chain sc
                    ON s.sequence_id = sc.next
            )
            SELECT *
            FROM sequence_chain
            "#
        )?;
    
        let sequences = stmt
            .query_map([sequence_id], |row| {
                Ok(Sequence {
                    sequence_id: row.get("sequence_id")?,
                    app_id: row.get("app_id")?,
                    sequence_name: row.get("sequence_name")?,
                    actions: serde_json::from_str(&row.get::<_, String>("actions")?).unwrap_or_default(),
                    root_sequences: serde_json::from_str(&row.get::<_, String>("root_sequences")?).unwrap_or_default(),
                    sub_sequences: serde_json::from_str(&row.get::<_, String>("sub_sequences")?).unwrap_or_default(),
                    next: row.get("next")?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
    
        if sequences.is_empty() {
            return Err("Sequence not found".into());
        }
    
        Ok(sequences)
    }

    
    pub fn update_sequence(&self, db: &Connection, sequence_id: &str, app_id: &str, sequence_name: &str, actions: &[String], root_sequences: &HashMap<String, String>,
    sub_sequences: &HashMap<String, SubSequence>, next: Option<&str>) -> Result<(), Box<dyn Error>> {
        let actions_json = serde_json::to_string(actions)?;
        let root_sequences_json = serde_json::to_string(root_sequences)?;
        let sub_sequences_json = serde_json::to_string(sub_sequences)?;
    
        let query = "
            UPDATE sequences
            SET app_id = ?1,
                sequence_name = ?2,
                actions = ?3,
                root_sequences = ?4,
                sub_sequences = ?5,
                next = ?6
            WHERE sequence_id = ?7
        ";
    
        db.execute(query, (
            app_id,
            sequence_name,
            actions_json,
            root_sequences_json,
            sub_sequences_json,
            next,
            sequence_id,
        ))?;
    
        Ok(())
    }

    pub fn delete_sequence(&self,db: &Connection,sequence_id: &str) -> Result<(), Box<dyn Error>> {
        let query = "DELETE FROM sequences WHERE sequence_id = ?1";

        db.execute(query, [sequence_id])?;

        Ok(())
    }
}
