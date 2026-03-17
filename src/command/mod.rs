use std::fmt::format;

use crate::{command, database::db::Database};

pub async fn command_parser(db:&Database, command:&str) -> Result<String, String> {
    let splitted_command: Vec<&str> = command.split_whitespace().collect();


    match splitted_command.as_slice() {
        ["SET", key, value, "EXP", ttl] =>{
            let ttl= ttl.parse::<u64>().expect("invalid time to live value");
            db.set(key.to_string(), value.to_string(), Some(ttl));
            Ok("+OK\r\n".to_string())
        }



        ["SET", key, value] =>{
            db.set(key.to_string(), value.to_string(), None);
            Ok("+OK\r\n".to_string())
        }


        ["GET", key] =>{
            if let Some(value) = db.get(key).await {
                let value: String = value;
                Ok(format!("${}\r\n{}\r\n", value.len(), value))
            } else {
                Ok("$-1{}\r\n".to_string())
            }
        }
        ["DEL", key] =>{
            if db.delete(key).await{
                Ok("$-1{}\r\n".to_string())
            }else {
                Ok("$-0{}\r\n".to_string())
            }
        }

        // List commands

        ["LPUSH", key, value] => {
            db.lpush(key.to_string(), value.to_string());
            Ok("+OK\r\n".to_string())
        }
        
        ["LPOP", key] => {
            if let Some(value) = db.lpop(key.to_string()).await {
                Ok(format!("${}\r\n{}\r\n", value.len(), value))
            } else {
                Ok("+OK\r\n".to_string())
            }
        }

        ["RPUSH", key, value] => {
            db.rpush(key.to_string(), value.to_string());
            Ok("+OK\r\n".to_string())
        }

        ["RPOP", key] => {
            if let Some(value) = db.rpop(key.to_string()).await {
                Ok(format!("${}\r\n{}\r\n", value.len(), value))
            } else {
                Ok("+OK\r\n".to_string())
            }
        }

         ["LRANGE", key, start, end] => {
            let start: usize = start.parse().expect("invalid start index");
            let end: usize = end.parse().expect("invalid end index");
            let values = db.lrange(key.to_string(), start, end).await;
            let response = values
                .iter()
                .map(|v| format!("${}\r\n{}\r\n", v.len(), v))
                .collect::<String>();
            Ok(format!("*{}\r\n{}", values.len(), response))
        }

        // Set commands

        ["SADD", key, value] => {
            let add = db.sadd(key.to_string(), value.to_string()).await;
            Ok(format!("${}\r\n", if add { 1 } else { 0 }))
        }

        ["SREM", key, value] => {
            let removed = db.srem(key.to_string(), value).await;
            Ok(format!("${}\r\n", if removed { 1 } else { 0 }))
        }

        ["SMEMBERS", key] => {
            if let Some(members) = db.smembers(key.to_string()).await {
                let mut response = format!("*{}\r\n", members.len());
                for member in members {
                    response.push_str(&format!("${}\r\n{}\r\n", member.len(), member));
                }
                Ok(response)
            } else {
                Ok(format!("*0\r\n"))
            }
        }

        ["SISMEMBER", key, value] => {
            let is_member = db.sismember(key.to_string(), value).await;
            Ok(format!("${}\r\n", if is_member { 1 } else { 0 }))
        }

        _ => Ok("-ERR\r\nUnknown command , try again!".to_string())
    }
}

