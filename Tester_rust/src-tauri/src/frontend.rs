
use std::{collections::HashMap};

use serde::{Deserialize, Serialize};

use crate::{db::DB, engine::{Action::{self, action}, Application, Sequence}};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ActionInfo {
    pub id: String,
    pub name: String,
    #[serde(rename = "Type")]
    pub action_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SequenceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ChildApplicationInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Response {
    pub success: bool,
    pub data: serde_json::Value,
    pub error: String,
}

fn convert_actions(actions: Vec<action::Action>) -> Vec<ActionInfo> {
    actions.into_iter().map(|action| ActionInfo {
        id: action.action_id.to_string(),
        name: action.action_type.clone(),
        action_type: action.action_type,
    }).collect()
}

fn convert_sequences(sequences: Vec<Sequence::sequence::Sequence>) -> Vec<SequenceInfo> {
    sequences.into_iter().map(|sequence| SequenceInfo {
        id: sequence.sequence_id.to_string(),
        name: sequence.sequence_name,
    }).collect()
}

fn convert_children(children: Vec<Application::applciation::Application>) -> Vec<ChildApplicationInfo> {
    children.into_iter().map(|child| ChildApplicationInfo {
        id: child.app_id.to_string(),
        name: child.app_name,
    }).collect()
}

fn error_response(error: impl ToString) -> Response {
    Response {
        success: false,
        data: serde_json::Value::Null,
        error: error.to_string(),
    }
}

#[tauri::command]
pub async fn get_applications(app_ids:Vec<String>)->Response{
    let applications=match DB.application_obj.get_applications_by_ids(app_ids).await{
        Ok(apps) => apps,
        Err(e) => { return error_response(e) }
    };

    let mut results = Vec::new();

    for app in applications {
        let actions = match DB.action_obj.get_actions(app.actions.clone()).await {
            Ok(actions) => actions,
            Err(e) => {
                return error_response(e)
            }
        };

        let mut action_info = Vec::new();

        for (action_id,action_type) in actions {
            let action_name = match action_type.as_str() {
                "http" => {
                    match DB.action_obj.get_http_action(action_id.clone()).await {
                        Ok(http_action) => http_action.action_name,
                        Err(e) => {
                            return error_response(e)
                        }
                    }
                }

                "ws" => {
                    match DB.action_obj.get_ws_action(action_id.clone()).await {
                        Ok(ws_action) => ws_action.action_name,
                        Err(e) => {
                            return error_response(e)
                        }
                    }
                }

                _ => action_type.clone(),
            };

            action_info.push(ActionInfo {
                id: action_id,
                name: action_name,
                action_type: action_type,
            });
        }

        let sequences = match DB.sequence_obj.get_sequences(app.sequences.clone()).await {
            Ok(sequences) => sequences,
            Err(e) => {
                return error_response(e)
            }
        };

        let children = match DB.application_obj.get_applications_by_ids(app.children.clone()).await {
            Ok(children) => children,
            Err(e) => {
                return error_response(e)
            }
        };

        results.push(serde_json::json!({
            "app": app,
            "actions": action_info,
            "sequences": convert_sequences(sequences),
            "children": convert_children(children)
        }));
    }

    Response {
        success: true,
        data: serde_json::json!(results),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn create_application(app_name: String, parent_app_id: String) -> Response {
    
    let app = match DB.application_obj.create_application(app_name.clone(), parent_app_id.clone()).await {
        Ok(app) => app,
        Err(e) => return error_response(e),
    };

    if let Err(e) = DB.application_obj.register_child(parent_app_id, app.app_id.clone()).await {
        return error_response(e);
    }

    Response {
        success: true,
        data: serde_json::json!(app),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn create_http_action(action_name: String, action_type: String, app_id: String) -> Response {
    

    let default_opts = Action::HttpAction::HttpActionOpts {
        method: "GET".to_string(),
        url: String::new(),
        headers: HashMap::new(),
        query: HashMap::new(),
        body: "{}".as_bytes().to_vec(),
        cookies: HashMap::new(),
    };

    let environment_id = "0".to_string();

    let action_id = match DB.action_obj.create_http_action( app_id.clone(),action_name.clone(), default_opts.clone(), environment_id).await {
        Ok(id) => id,
        Err(e) => return error_response(e),
    };

    match DB.application_obj.register_action(app_id, action_id.clone()).await{
        Ok(idk)=>{},
        Err(e)=>return error_response(e)
    }

    match DB.action_obj.register_action(action_type, action_id.clone()).await {
        Ok(())=>{},
        Err(e)=> return  error_response(e)
    }

    Response {
        success: true,
        data: serde_json::json!(action_id),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn create_ws_action(action_name: String, action_type: String, app_id: String) -> Response {
    

    let default_opts = Action::WsAction::WSOpts {
        url: String::new(),
        headers: HashMap::new(),
        query_params: HashMap::new(),
        subprotocols: Vec::new(),
        handshake_timeout:5,
        write_timeout: 10,
    };

    let environment_id = "0".to_string();

    

    let action_id = match DB.action_obj.create_ws_action(app_id.clone(), action_name.clone(), "".to_string(), default_opts.clone(), Vec::<Action::WsAction::WSMessage>::new(),environment_id).await {
        Ok(id) => id,
        Err(e) => return error_response(e),
    };


    match DB.action_obj.register_action(action_type, action_id.clone()).await {
        Ok(())=>{},
        Err(e)=> return  error_response(e)
    }

    if let Err(e) = DB.application_obj.register_action( app_id.clone(), action_id.clone()).await {
        return error_response(e);
    }

    Response {
        success: true,
        data: serde_json::json!(action_id),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn get_http_action( action_id: String) -> Response {
    
    let action = match DB.action_obj.get_http_action( action_id.clone()).await {
        Ok(action) => action,
        Err(e) => return error_response(e),
    };

    Response {
        success: true,
        data: serde_json::json!(action),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn get_ws_action(action_id: String) -> Response {
 
    let action = match DB.action_obj.get_ws_action(action_id.clone()).await {
        Ok(action) => action,
        Err(e) => return error_response(e),
    };

    Response {
        success: true,
        data: serde_json::json!(action),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn get_sequence( sequence_id: String) -> Response {
    let sequence = match DB.sequence_obj.get_sequence( sequence_id.clone()).await {
        Ok(sequence) => sequence,
        Err(e) => return error_response(e),
    };

    Response {
        success: true,
        data: serde_json::json!(sequence),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn create_sequence( sequence_name: String, app_id: String) -> Response {
    let sequence_id = match DB.sequence_obj.create_sequence(sequence_name.clone(), app_id.clone(),HashMap::new(), "".to_string()).await {
        Ok(sequence_id) => sequence_id,
        Err(e) => return error_response(e),
    };

    if let Err(e) = DB.application_obj.register_sequence(app_id.clone(), sequence_id.clone()).await {
        return error_response(e);
    }

    Response {
        success: true,
        data: serde_json::json!(sequence_id),
        error: String::new(),
    }
}

#[tauri::command]
pub async fn save_http_action(action: Action::HttpAction::HttpAction) -> Response {

    match DB.action_obj.update_http_action(action).await {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e)
    }
}

#[tauri::command]
pub async fn save_ws_action(action: Action::WsAction::WSAction) -> Response {
    match DB.action_obj.update_ws_action(action).await {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e),
    }
}

#[tauri::command]
pub async fn save_sequence(sequence: Sequence::sequence::Sequence) -> Response {
    match DB.sequence_obj.update_sequence(sequence).await {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e),
    }
}

#[tauri::command]
pub async fn delete_application(id: String) -> Response {
    let result: Result<(), String> = async {
        // 1. Get application
        let application = DB.application_obj.get_application_by_id(id.clone()).await?;

        // 2. Delete all actions
        let actions = DB.action_obj.get_actions(application.actions.clone()).await?;
        let mut http_action_ids: Vec<String> = Vec::new();
        let mut ws_action_ids: Vec<String> = Vec::new();
        for (action_id, action_type) in actions {
            match action_type.as_str() {
                "http" => {
                    http_action_ids.push(action_id);
                }
                "ws" => {
                    ws_action_ids.push(action_id);
                }
                _ => {
                    return Err("Unknown action type".to_string());
                }
            }
        }

        DB.action_obj.delete_http_actions(http_action_ids).await?;
        DB.action_obj.delete_ws_actions(ws_action_ids).await?;

        // 3. Delete all sequences
        for sequence_id in application.sequences {
            DB.sequence_obj.delete_sequence(sequence_id).await?;
        }

        // 4. Move children to parent application
        let parent_id = application.parent_app_id.clone();
        
        for child_id in application.children {
            DB.application_obj
                .register_child(parent_id.clone(), child_id)
                .await?;
        }
        
        // 5. Delete application
        DB.application_obj.delete_application(id).await?;

        Ok(())
    }
    .await;

    match result {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e),
    }
}

#[tauri::command]
pub async fn delete_http_action(id: String) -> Response {
    match DB.action_obj.delete_http_action(id).await {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e),
    }
}

#[tauri::command]
pub async fn delete_ws_action(id: String) -> Response {
    match DB.action_obj.delete_ws_action(id).await {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e),
    }
}

#[tauri::command]
pub async fn delete_sequence(id: String) -> Response {
    match DB.sequence_obj.delete_sequence(id).await {
        Ok(_) => Response {
            success: true,
            data: serde_json::Value::Null,
            error: String::new(),
        },
        Err(e) => error_response(e),
    }
}