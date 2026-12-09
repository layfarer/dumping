use redis_module::{Context, NextArg, RedisError, RedisResult, RedisString, RedisValue};

use crate::user_session::{FIELD_SESSION_ID, UserSession};

pub fn logout(ctx: &Context, args: Vec<RedisString>) -> RedisResult {
    if args.len() != 3 {
        return Err(RedisError::WrongArity);
    }
    let mut args = args.into_iter().skip(1);

    let user_id = args.next_string()?;
    let session_id = args.next_string()?;
    let user_session = UserSession::from_id(&user_id);

    let key = user_session.open_key(ctx);
    if key.is_empty() {
        return Ok(RedisValue::SimpleStringStatic("NOT_FOUND"));
    }
    let Some(stored_session_id) = key.hash_get(FIELD_SESSION_ID)? else {
        return Ok(RedisValue::SimpleStringStatic("STALE"));
    };
    if stored_session_id.try_as_str()? != session_id.as_str() {
        return Ok(RedisValue::SimpleStringStatic("STALE"));
    }

    key.delete()?;
    ctx.replicate_verbatim();

    Ok(RedisValue::SimpleStringStatic("OK"))
}
