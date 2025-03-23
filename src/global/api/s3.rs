use crate::config::aws::get_bucket;
use crate::global::errors::CustomError;

// middleware에서 bucket 꺼내오는 방식으로?
// image, proof 두 개 도메인으로 bucket 전달하는 방식 대신으로
pub async fn presign_url(key: &str, file_type: &str) -> Result<String, Box<CustomError>> {
    // 생성하지 않고 돌려쓸 수 있는 방법?
    let bucket = get_bucket();

    let url = bucket
        .presign_put(&format!("{}/raw/{}", file_type, key), 600, None, None)
        .await
        .map_err(|e| {
            let err_msg = format!("{:?}", &e);
            tracing::error!("{}", err_msg);

            Box::new(CustomError::Unexpected(e.into()))
        })?;

    Ok(url)
}
