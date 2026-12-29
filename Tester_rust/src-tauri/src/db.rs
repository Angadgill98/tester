use std::collections::HashMap;

use deadpool_sqlite::{Config, Pool, Runtime, rusqlite};

use crate::engine::{Action::{HttpAction::{HttpAction, HttpActionOpts}, WsAction::{WSAction, WSMessage, WSOpts}}, Application::applciation::{Application}, Environment::environment::Environment, Sequence::sequence::{Sequence, SubSequence}};






pub struct Database{
    pub sql_pool:Pool,
    pub action_obj:ActionRepo,
    pub sequence_obj:SequenceRepo,
    pub application_obj:ApplicationRepo,
    
}

use std::sync::LazyLock;
pub static DB: LazyLock<Database> = LazyLock::new(|| {
    Database::new("../testflow.db")
});

impl Database {
    pub fn new(db_path: &str) -> Self {
        let cfg = Config::new(db_path);

        let pool = cfg
            .create_pool(Runtime::Tokio1)
            .unwrap();

        Self {
            sql_pool: pool.clone(),
            action_obj: ActionRepo::new(pool.clone()),
            sequence_obj: SequenceRepo::new(pool.clone()),
            application_obj:ApplicationRepo::new(pool.clone())
        }
    }
}

//each repo get a shareed pool using a clone not that each repo ahs their own pool
pub struct ActionRepo{
    pool: Pool,
}

impl ActionRepo {
    fn new(pool: Pool) -> Self {
        Self {
            pool,
        }
    }
}


//Action 
impl ActionRepo {
    pub async fn register_action(&self,action_type:String,action_id:String)-> Result<(), String> {
        let query = "INSERT INTO actions (action_id, action_type) VALUES (?1, ?2)";
        let db=self.pool.get().await.map_err(|e| e.to_string())?;

        db.interact(move |conn| {
            conn.execute(query, [&action_id, &action_type])
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(())
    }

    pub async fn register_actions(&self,action_types:Vec<String>,action_ids:Vec<String>)-> Result<(), String> {
        if action_types.len() != action_ids.len() {
            return Err("Action types and IDs must have equal lengths".to_string());
        }
    
        if action_ids.is_empty() {
            return Ok(());
        }
    
        let mut query = String::from(
            "INSERT INTO actions (action_id, action_type) VALUES "
        );
    
        let mut params = Vec::new();
    
        for (i, (action_id, action_type)) in
            action_ids.into_iter().zip(action_types.into_iter()).enumerate()
        {
            if i > 0 {
                query.push_str(", ");
            }
    
            let index = i * 2 + 1;
    
            query.push_str(&format!("(?{}, ?{})", index, index + 1));
    
            params.push(rusqlite::types::Value::Text(action_id));
            params.push(rusqlite::types::Value::Text(action_type));
        }
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(&query, rusqlite::params_from_iter(params))
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(())
    }

    pub async fn get_action(&self,action_id:String)-> Result<(String, String), String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.query_row(
                "SELECT action_id, action_type FROM actions WHERE action_id = ?1",
                [&action_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                    ))
                },
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn get_actions(&self,action_ids:Vec<String>)-> Result<Vec<(String, String)>, String> {
        if action_ids.is_empty() {
            return Ok(Vec::new());
        }
    
        let placeholders = (1..=action_ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");
    
        let query = format!(
            "SELECT action_id, action_type FROM actions WHERE action_id IN ({})",
            placeholders
        );
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            let mut stmt = conn.prepare(&query)?;
    
            let rows = stmt.query_map(
                rusqlite::params_from_iter(action_ids.iter()),
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                    ))
                },
            )?;
    
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_action(&self,action_id:String)-> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM actions WHERE action_id = ?1",
                [&action_id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }
}

//HttpAction
impl ActionRepo{
    pub async fn create_http_action(&self,app_id:String,action_name:String,opts:HttpActionOpts,env_id:String)-> Result<String, String> {
        let action_id = uuid::Uuid::new_v4().to_string();
    
        let opts = serde_json::to_string(&opts)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let action_id_clone = action_id.clone();
        let app_id_clone = app_id.clone();
    
        db.interact(move |conn| {
    
            conn.execute(
                "INSERT INTO http_actions (action_id, action_name, app_id, environment_id, opts)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                [
                    &action_id_clone,
                    &action_name,
                    &app_id_clone,
                    &env_id,
                    &opts,
                ],
            )?;
    
            Ok::<(), rusqlite::Error>(())
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(action_id)
    }

    pub async fn get_http_action(&self,action_id:String)-> Result<HttpAction, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let result = db.interact(move |conn| {
            conn.query_row(
                "SELECT action_id, action_name, app_id, opts,environment_id
                 FROM http_actions
                 WHERE action_id = ?1",
                [&action_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                    ))
                },
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let opts: HttpActionOpts =
            serde_json::from_str(&result.3).map_err(|e| e.to_string())?;
    
        Ok(HttpAction {
            action_id: result.0,
            action_name: result.1,
            app_id: result.2,
            opts,
            environment_id:result.4
        })
    }

    pub async fn get_http_actions(&self,action_ids:Vec<String>)-> Result<Vec<HttpAction>, String> {
        if action_ids.is_empty() {
            return Ok(Vec::new());
        }
    
        let placeholders = (1..=action_ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");
    
        let query = format!(
            "SELECT action_id, action_name, app_id, opts
             FROM http_actions
             WHERE action_id IN ({})",
            placeholders
        );
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let results = db.interact(move |conn| {
            let mut stmt = conn.prepare(&query)?;
    
            let rows = stmt.query_map(
                rusqlite::params_from_iter(action_ids.iter()),
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        
                    ))
                },
            )?;
    
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let mut http_actions = Vec::new();
    
        for result in results {
            let opts: HttpActionOpts =
                serde_json::from_str(&result.3).map_err(|e| e.to_string())?;
    
            http_actions.push(HttpAction {
                action_id: result.0,
                action_name: result.1,
                app_id: result.2,
                opts,
                environment_id:result.4
            });
        }
    
        Ok(http_actions)
    }

    pub async fn update_http_action(&self,http_action:HttpAction)-> Result<usize, String> {
        let opts = serde_json::to_string(&http_action.opts)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE http_actions
                 SET action_name = ?1,
                     app_id = ?2,
                     opts = ?3,
                     environment_id = ?4
                 WHERE action_id = ?5",
                [
                    &http_action.action_name,
                    &http_action.app_id,
                    &opts,
                    &http_action.environment_id,
                    &http_action.action_id,
                ],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_http_action(&self,http_action_id:String)-> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM http_actions WHERE action_id = ?1",
                [&http_action_id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_http_actions(&self, action_ids: Vec<String>) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            let mut total_deleted = 0;
    
            for action_id in action_ids {
                total_deleted += conn.execute(
                    "DELETE FROM http_actions WHERE action_id = ?1",
                    [&action_id],
                )?;
            }
    
            Ok::<usize, rusqlite::Error>(total_deleted)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }
}

//WsAction
impl ActionRepo{
    pub async fn create_ws_action(&self,app_id: String,action_name: String,executor_type: String,
        opts: WSOpts,messages: Vec<WSMessage>,environment_id: String,) -> Result<String, String> {
        let action_id = uuid::Uuid::new_v4().to_string();
    
        let opts_json = serde_json::to_string(&opts)
            .map_err(|e| e.to_string())?;
    
        let messages_json = serde_json::to_string(&messages)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let action_id_clone = action_id.clone();
    
        db.interact(move |conn| {
            conn.execute(
                "INSERT INTO ws_actions
                 (action_id, app_id, action_name, executor_type, opts, messages, environment_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                (
                    &action_id_clone,
                    &app_id,
                    &action_name,
                    &executor_type,
                    &opts_json,
                    &messages_json,
                    &environment_id,
                ),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(action_id)
    }

    pub async fn get_ws_action(&self,action_id: String,) -> Result<WSAction, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let result = db.interact(move |conn| {
            conn.query_row(
                "SELECT action_id, app_id, action_name, opts, messages, environment_id
                 FROM ws_actions
                 WHERE action_id = ?1",
                [&action_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                    ))
                },
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(WSAction {
            action_id: result.0,
            app_id: result.1,
            action_name: result.2,
            opts: serde_json::from_str(&result.3).map_err(|e| e.to_string())?,
            messages: serde_json::from_str(&result.4).map_err(|e| e.to_string())?,
            environment_id: result.5,
        })
    }

    pub async fn get_ws_actions(&self,ids: Vec<String>,) -> Result<Vec<WSAction>, String> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
    
        let placeholders = (1..=ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");
    
        let query = format!(
            "SELECT action_id, app_id, action_name, opts, messages, environment_id
             FROM ws_actions
             WHERE action_id IN ({})",
            placeholders
        );
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let results = db.interact(move |conn| {
            let mut stmt = conn.prepare(&query)?;
    
            let rows = stmt.query_map(
                rusqlite::params_from_iter(ids.iter()),
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                    ))
                },
            )?;
    
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let mut actions = Vec::new();
    
        for result in results {
            actions.push(WSAction {
                action_id: result.0,
                app_id: result.1,
                action_name: result.2,
                opts: serde_json::from_str(&result.3).map_err(|e| e.to_string())?,
                messages: serde_json::from_str(&result.4).map_err(|e| e.to_string())?,
                environment_id: result.5,
            });
        }
    
        Ok(actions)
    }

    pub async fn update_ws_action(&self,ws_action: WSAction) -> Result<usize, String> {
        let opts_json = serde_json::to_string(&ws_action.opts)
            .map_err(|e| e.to_string())?;
    
        let messages_json = serde_json::to_string(&ws_action.messages)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE ws_actions
                 SET app_id = ?1,
                     action_name = ?2,
                     opts = ?3,
                     messages = ?4,
                     environment_id = ?5
                 WHERE action_id = ?6",
                (
                    &ws_action.app_id,
                    &ws_action.action_name,
                    &opts_json,
                    &messages_json,
                    &ws_action.environment_id,
                    &ws_action.action_id,
                ),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }
    
    pub async fn delete_ws_action(&self,action_id: String,) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM ws_actions WHERE action_id = ?1",
                [&action_id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_ws_actions(&self, action_ids: Vec<String>) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            let mut total_deleted = 0;
    
            for action_id in action_ids {
                total_deleted += conn.execute(
                    "DELETE FROM ws_actions WHERE action_id = ?1",
                    [&action_id],
                )?;
            }
    
            Ok::<usize, rusqlite::Error>(total_deleted)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }
}


pub struct SequenceRepo{
    pool: Pool,
}

impl SequenceRepo {
    fn new(pool: Pool) -> Self {
        Self {
            pool,
        }
    }
}


impl SequenceRepo {
    pub async fn create_sequence(&self,sequence_name:String,app_id:String,sub_sequences: HashMap<String, SubSequence>,next:String)-> Result<String, String> {
        let sequence_id = uuid::Uuid::new_v4().to_string();
    
        let sub_sequences_json = serde_json::to_string(&sub_sequences)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let id = sequence_id.clone();
    
        db.interact(move |conn| {
            conn.execute(
                "INSERT INTO sequences
                (sequence_id, app_id, sequence_name, sub_sequences, next)
                VALUES (?1, ?2, ?3, ?4, ?5)",
                (
                    &id,
                    &app_id,
                    &sequence_name,
                    &sub_sequences_json,
                    &next,
                ),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(sequence_id)
    }

    pub async fn get_sequence(&self,sequence_id: String) -> Result<Sequence, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let result = db.interact(move |conn| {
            conn.query_row(
                "SELECT sequence_id, app_id, sequence_name, actions,
                        root_sequences, sub_sequences, next
                 FROM sequences
                 WHERE sequence_id = ?1",
                [&sequence_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, Option<String>>(6)?,
                    ))
                },
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let (sequence_id, app_id, sequence_name, actions_json,
            root_sequences_json, sub_sequences_json, next) = result;
    
        Ok(Sequence {
            sequence_id,
            app_id,
            sequence_name,
            actions: serde_json::from_str(&actions_json).map_err(|e| e.to_string())?,
            root_sequences: serde_json::from_str(&root_sequences_json).map_err(|e| e.to_string())?,
            sub_sequences: serde_json::from_str(&sub_sequences_json).map_err(|e| e.to_string())?,
            next,
        })
    }

    pub async fn get_sequences(&self,sequence_ids: Vec<String>) -> Result<Vec<Sequence>, String> {
        if sequence_ids.is_empty() {
            return Ok(Vec::new());
        }
    
        let placeholders = (1..=sequence_ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");
    
        let query = format!(
            "SELECT sequence_id, app_id, sequence_name, actions,
                    root_sequences, sub_sequences, next
             FROM sequences
             WHERE sequence_id IN ({})",
            placeholders
        );
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let rows = db.interact(move |conn| {
            let mut stmt = conn.prepare(&query)?;
    
            let rows = stmt.query_map(
                rusqlite::params_from_iter(sequence_ids.iter()),
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, Option<String>>(6)?,
                    ))
                },
            )?;
    
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let mut sequences = Vec::new();
    
        for (sequence_id, app_id, sequence_name, actions_json,
             root_sequences_json, sub_sequences_json, next) in rows
        {
            sequences.push(Sequence {
                sequence_id,
                app_id,
                sequence_name,
                actions: serde_json::from_str(&actions_json)
                    .map_err(|e| e.to_string())?,
                root_sequences: serde_json::from_str(&root_sequences_json)
                    .map_err(|e| e.to_string())?,
                sub_sequences: serde_json::from_str(&sub_sequences_json)
                    .map_err(|e| e.to_string())?,
                next,
            });
        }
    
        Ok(sequences)
    }

    pub async fn update_sequence(&self,sequence:Sequence) -> Result<usize, String> {
        let actions_json = serde_json::to_string(&sequence.actions)
            .map_err(|e| e.to_string())?;
    
        let root_sequences_json = serde_json::to_string(&sequence.root_sequences)
            .map_err(|e| e.to_string())?;
    
        let sub_sequences_json = serde_json::to_string(&sequence.sub_sequences)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE sequences
                 SET app_id = ?1,
                     sequence_name = ?2,
                     actions = ?3,
                     root_sequences = ?4,
                     sub_sequences = ?5,
                     next = ?6
                 WHERE sequence_id = ?7",
                (
                    &sequence.app_id,
                    &sequence.sequence_name,
                    &actions_json,
                    &root_sequences_json,
                    &sub_sequences_json,
                    &sequence.next,
                    &sequence.sequence_id,
                ),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_sequence(&self,sequence_id: String,) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM sequences WHERE sequence_id = ?1",
                [&sequence_id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn get_sequence_chain(&self,sequence_id: String,) -> Result<Vec<Sequence>, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let rows = db.interact(move |conn| {
            let mut stmt = conn.prepare(
                r#"
                WITH RECURSIVE sequence_chain AS (
                    SELECT *
                    FROM sequences
                    WHERE sequence_id = ?1
    
                    UNION ALL
    
                    SELECT s.*
                    FROM sequences s
                    INNER JOIN sequence_chain sc
                        ON s.sequence_id = sc.next
                )
                SELECT *
                FROM sequence_chain
                "#
            )?;
    
            let sequences = stmt
                .query_map([&sequence_id], |row| {
                    Ok((
                        row.get::<_, String>("sequence_id")?,
                        row.get::<_, String>("app_id")?,
                        row.get::<_, String>("sequence_name")?,
                        row.get::<_, String>("actions")?,
                        row.get::<_, String>("root_sequences")?,
                        row.get::<_, String>("sub_sequences")?,
                        row.get::<_, Option<String>>("next")?,
                    ))
                })?
                .collect::<Result<Vec<_>, rusqlite::Error>>()?;
    
            Ok::<_, rusqlite::Error>(sequences)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        if rows.is_empty() {
            return Err("Sequence not found".to_string());
        }
    
        let mut sequences = Vec::new();
    
        for (sequence_id, app_id, sequence_name, actions_json,
             root_sequences_json, sub_sequences_json, next) in rows
        {
            sequences.push(Sequence {
                sequence_id,
                app_id,
                sequence_name,
                actions: serde_json::from_str(&actions_json).map_err(|e| e.to_string())?,
                root_sequences: serde_json::from_str(&root_sequences_json).map_err(|e| e.to_string())?,
                sub_sequences: serde_json::from_str(&sub_sequences_json).map_err(|e| e.to_string())?,
                next,
            });
        }
    
        Ok(sequences)
    }


}


pub struct ApplicationRepo{
    pool: Pool,
}

impl ApplicationRepo {
    fn new(pool: Pool) -> Self {
        Self {
            pool,
        }
    }
}

impl ApplicationRepo{
    
    pub async fn create_application(&self, app_name: String, parent_app_id: String) -> Result<Application, String> {
        let app_id = uuid::Uuid::new_v4().to_string();
    
        let actions: Vec<String> = Vec::new();
        let sequences: Vec<String> = Vec::new();
        let children: Vec<String> = Vec::new();
    
        let actions_json = serde_json::to_string(&actions).map_err(|e| e.to_string())?;
        let sequences_json = serde_json::to_string(&sequences).map_err(|e| e.to_string())?;
        let children_json = serde_json::to_string(&children).map_err(|e| e.to_string())?;
    
        let id = app_id.clone();
        let name = app_name.clone();
        let parent_id = parent_app_id.clone();
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "INSERT INTO applications
                (id, name, parent_app_id, action_ids, sequence_ids, children)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    &id,
                    &name,
                    &parent_id,
                    &actions_json,
                    &sequences_json,
                    &children_json,
                ),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(Application {
            app_id,
            app_name,
            parent_app_id,
            environment_id: None,
            actions,
            sequences,
            children,
        })
    }

    pub async fn get_application_by_id(&self, app_id: String) -> Result<Application, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let result = db.interact(move |conn| {
            conn.query_row(
                "SELECT id, name, parent_app_id, environment_id,
                        action_ids, sequence_ids, children
                 FROM applications
                 WHERE id = ?1",
                [&app_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                    ))
                },
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let (
            app_id,
            app_name,
            parent_app_id,
            environment_id,
            actions_json,
            sequences_json,
            children_json,
        ) = result;
    
        Ok(Application {
            app_id,
            app_name,
            parent_app_id,
            environment_id,
            actions: serde_json::from_str(&actions_json).map_err(|e| e.to_string())?,
            sequences: serde_json::from_str(&sequences_json).map_err(|e| e.to_string())?,
            children: serde_json::from_str(&children_json).map_err(|e| e.to_string())?,
        })
    }

    pub async fn get_applications_by_ids(&self, app_ids: Vec<String>) -> Result<Vec<Application>, String> {
        if app_ids.is_empty() {
            return Ok(Vec::new());
        }
    
        let placeholders = (1..=app_ids.len())
            .map(|i| format!("?{}", i))
            .collect::<Vec<String>>()
            .join(", ");
    
        let query = format!(
            "SELECT id, name, parent_app_id, environment_id,
                    action_ids, sequence_ids, children
             FROM applications
             WHERE id IN ({})",
            placeholders
        );
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        let rows = db.interact(move |conn| {
            let mut stmt = conn.prepare(&query)?;
    
            let rows = stmt.query_map(
                rusqlite::params_from_iter(app_ids.iter()),
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                    ))
                },
            )?;
    
            rows.collect::<Result<Vec<_>, rusqlite::Error>>()
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        let mut applications = Vec::new();
    
        for (app_id, app_name, parent_app_id, environment_id, actions_json, sequences_json, children_json) in rows {
            applications.push(Application {
                app_id,
                app_name,
                parent_app_id,
                environment_id,
                actions: serde_json::from_str(&actions_json).map_err(|e| e.to_string())?,
                sequences: serde_json::from_str(&sequences_json).map_err(|e| e.to_string())?,
                children: serde_json::from_str(&children_json).map_err(|e| e.to_string())?,
            });
        }
    
        Ok(applications)
    }

    pub async fn register_action(&self,app_id: String,action_id: String,) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE applications
                 SET action_ids = json_insert(action_ids, '$[#]', ?1)
                 WHERE id = ?2",
                (&action_id, &app_id),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn register_sequence(&self,app_id: String,sequence_id: String,) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE applications
                 SET sequence_ids = json_insert(sequence_ids, '$[#]', ?1)
                 WHERE id = ?2",
                (&sequence_id, &app_id),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn register_child(&self,app_id: String,child_id: String,) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE applications
                 SET children = json_insert(children, '$[#]', ?1)
                 WHERE id = ?2",
                (&child_id, &app_id),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_application(&self, id: String) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM applications WHERE id = ?1",
                [&id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_applications(&self, id: String) -> Result<usize, String> {
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM applications WHERE id = ?1",
                [&id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

}




pub struct EnvironmentRepo{
    pool: Pool,
}

impl EnvironmentRepo {
    fn new(pool: Pool) -> Self {
        Self {
            pool,
        }
    }
}

impl EnvironmentRepo{
    
    pub async fn create_environment(&self,app_id:String,environment_name:String) -> Result<Environment, String> {
        let environment_id = uuid::Uuid::new_v4().to_string();
        
        let keys_values: HashMap<String, serde_json::Value> = HashMap::new();
    
        let keys_values_json = serde_json::to_string(&keys_values)
            .map_err(|e| e.to_string())?;
    
        let id = environment_id.clone();
        let app = app_id.clone();
        let name = environment_name.clone();
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "INSERT INTO environments
                    (environment_id, app_id, environment_name, keys_values)
                    VALUES (?1, ?2, ?3, ?4)",
                (&id, &app, &name, &keys_values_json),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    
        Ok(Environment {
            environment_id,
            app_id,
            environment_name,
            keys_values,
        })
    }

    pub async fn update_environment(&self,environment: Environment,) -> Result<usize, String> {
    
        let keys_values_json = serde_json::to_string(&environment.keys_values)
            .map_err(|e| e.to_string())?;
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "UPDATE environments
                 SET app_id = ?1,
                     environment_name = ?2,
                     keys_values = ?3
                 WHERE environment_id = ?4",
                (
                    &environment.app_id,
                    &environment.environment_name,
                    &keys_values_json,
                    &environment.environment_id,
                ),
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

    pub async fn delete_environment(&self,environment_id: String,) -> Result<usize, String> {
    
        let db = self.pool.get().await.map_err(|e| e.to_string())?;
    
        db.interact(move |conn| {
            conn.execute(
                "DELETE FROM environments WHERE environment_id = ?1",
                [&environment_id],
            )
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
    }

}


