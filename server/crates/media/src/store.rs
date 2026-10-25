//! Where variant files live. Local disk now; S3/R2 behind the `s3` feature.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use bytes::Bytes;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("invalid storage key")]
    InvalidKey,
    #[error("storage io: {0}")]
    Io(#[from] std::io::Error),
    #[error("storage backend: {0}")]
    Backend(String),
}

#[async_trait]
pub trait MediaStore: Send + Sync {
    async fn put(&self, key: &str, bytes: Bytes, content_type: &str) -> Result<(), StoreError>;
    async fn get(&self, key: &str) -> Result<Bytes, StoreError>;
    /// Deletes every object under `prefix` (one image's variants).
    async fn delete_prefix(&self, prefix: &str) -> Result<(), StoreError>;
    fn public_url(&self, key: &str) -> String;
}

/// Keys are `img/ab/<sha256>/<variant>.<ext>`: only ASCII alphanumerics,
/// `/`, `.`, `-` and `_`, and no `..`.
fn check_key(key: &str) -> Result<(), StoreError> {
    let ok = !key.is_empty()
        && !key.starts_with('/')
        && !key
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'-' | b'_'));
    if ok {
        Ok(())
    } else {
        Err(StoreError::InvalidKey)
    }
}

/// Files under `root`, served by Caddy (or the API in dev) at `base_url`.
pub struct LocalDiskStore {
    root: PathBuf,
    base_url: String,
}

impl LocalDiskStore {
    pub fn new(root: impl Into<PathBuf>, base_url: impl Into<String>) -> Self {
        Self {
            root: root.into(),
            base_url: base_url.into().trim_end_matches('/').to_owned(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
}

#[async_trait]
impl MediaStore for LocalDiskStore {
    async fn put(&self, key: &str, bytes: Bytes, _content_type: &str) -> Result<(), StoreError> {
        check_key(key)?;
        let path = self.root.join(key);
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        // Write then rename so readers never see a partial file.
        let tmp = path.with_extension("tmp");
        tokio::fs::write(&tmp, &bytes).await?;
        tokio::fs::rename(&tmp, &path).await?;
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<Bytes, StoreError> {
        check_key(key)?;
        Ok(Bytes::from(tokio::fs::read(self.root.join(key)).await?))
    }

    async fn delete_prefix(&self, prefix: &str) -> Result<(), StoreError> {
        check_key(prefix)?;
        match tokio::fs::remove_dir_all(self.root.join(prefix)).await {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            r => Ok(r?),
        }
    }

    fn public_url(&self, key: &str) -> String {
        format!("{}/{key}", self.base_url)
    }
}

#[cfg(feature = "s3")]
pub use s3::S3Store;

#[cfg(feature = "s3")]
mod s3 {
    use super::*;
    use object_store::{ObjectStore, PutPayload, aws::AmazonS3Builder, path::Path as ObjPath};

    /// Any S3-compatible bucket: Cloudflare R2, MinIO, AWS.
    pub struct S3Store {
        inner: object_store::aws::AmazonS3,
        base_url: String,
    }

    impl S3Store {
        pub fn new(
            endpoint: &str,
            bucket: &str,
            key_id: &str,
            secret: &str,
            base_url: &str,
        ) -> Result<Self, StoreError> {
            let inner = AmazonS3Builder::new()
                .with_endpoint(endpoint)
                .with_bucket_name(bucket)
                .with_access_key_id(key_id)
                .with_secret_access_key(secret)
                .with_region("auto")
                .with_allow_http(endpoint.starts_with("http://"))
                .with_virtual_hosted_style_request(false)
                .build()
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            Ok(Self {
                inner,
                base_url: base_url.trim_end_matches('/').to_owned(),
            })
        }
    }

    #[async_trait]
    impl MediaStore for S3Store {
        async fn put(&self, key: &str, bytes: Bytes, content_type: &str) -> Result<(), StoreError> {
            check_key(key)?;
            let mut attrs = object_store::Attributes::new();
            attrs.insert(
                object_store::Attribute::ContentType,
                content_type.to_owned().into(),
            );
            attrs.insert(
                object_store::Attribute::CacheControl,
                "public, max-age=31536000, immutable".into(),
            );
            let opts = object_store::PutOptions {
                attributes: attrs,
                ..Default::default()
            };
            self.inner
                .put_opts(&ObjPath::from(key), PutPayload::from(bytes), opts)
                .await
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            Ok(())
        }

        async fn get(&self, key: &str) -> Result<Bytes, StoreError> {
            check_key(key)?;
            let r = self
                .inner
                .get(&ObjPath::from(key))
                .await
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            r.bytes()
                .await
                .map_err(|e| StoreError::Backend(e.to_string()))
        }

        async fn delete_prefix(&self, prefix: &str) -> Result<(), StoreError> {
            check_key(prefix)?;
            let list = self.inner.list(Some(&ObjPath::from(prefix)));
            let paths: Vec<_> = futures::TryStreamExt::try_collect::<Vec<_>>(list)
                .await
                .map_err(|e| StoreError::Backend(e.to_string()))?;
            for meta in paths {
                self.inner
                    .delete(&meta.location)
                    .await
                    .map_err(|e| StoreError::Backend(e.to_string()))?;
            }
            Ok(())
        }

        fn public_url(&self, key: &str) -> String {
            format!("{}/{key}", self.base_url)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_keys() {
        for k in [
            "",
            "/etc/passwd",
            "img/../secret",
            "img//x",
            "img/a b",
            "img/./x",
        ] {
            assert!(check_key(k).is_err(), "{k}");
        }
        assert!(check_key("img/ab/abcdef/card.avif").is_ok());
    }

    #[tokio::test]
    async fn local_put_and_delete() {
        let dir = tempfile::tempdir().unwrap();
        let store = LocalDiskStore::new(dir.path(), "https://media.example/");
        store
            .put(
                "img/ab/x/card.webp",
                Bytes::from_static(b"data"),
                "image/webp",
            )
            .await
            .unwrap();
        assert_eq!(
            std::fs::read(dir.path().join("img/ab/x/card.webp")).unwrap(),
            b"data"
        );
        assert_eq!(
            store.public_url("img/ab/x/card.webp"),
            "https://media.example/img/ab/x/card.webp"
        );
        store.delete_prefix("img/ab/x").await.unwrap();
        assert!(!dir.path().join("img/ab/x").exists());
        store.delete_prefix("img/ab/missing").await.unwrap();
    }
}

/// Runs only when `S3_TEST_ENDPOINT` points at an S3-compatible server
/// with bucket `mfb-test`, e.g.
/// `docker run -p 9010:9090 -e initialBuckets=mfb-test adobe/s3mock:3.12.0`.
#[cfg(all(test, feature = "s3"))]
mod s3_tests {
    use super::*;

    #[tokio::test]
    async fn s3_put_and_delete_prefix() {
        let Ok(endpoint) = std::env::var("S3_TEST_ENDPOINT") else {
            eprintln!("skipping: S3_TEST_ENDPOINT not set");
            return;
        };
        let store = S3Store::new(
            &endpoint,
            "mfb-test",
            "minioadmin",
            "minioadmin",
            "https://media.example",
        )
        .unwrap();
        store
            .put(
                "img/ab/s3test/card.webp",
                Bytes::from_static(b"one"),
                "image/webp",
            )
            .await
            .unwrap();
        store
            .put(
                "img/ab/s3test/card.avif",
                Bytes::from_static(b"two"),
                "image/avif",
            )
            .await
            .unwrap();
        let res = reqwest_get(&format!("{endpoint}/mfb-test/img/ab/s3test/card.webp")).await;
        assert_eq!(res, Some(b"one".to_vec()));
        store.delete_prefix("img/ab/s3test").await.unwrap();
        assert_eq!(
            reqwest_get(&format!("{endpoint}/mfb-test/img/ab/s3test/card.webp")).await,
            None
        );
        assert_eq!(
            store.public_url("img/ab/x/card.webp"),
            "https://media.example/img/ab/x/card.webp"
        );
    }

    /// Anonymous GET (the test bucket is public-read).
    async fn reqwest_get(url: &str) -> Option<Vec<u8>> {
        let out = tokio::process::Command::new("curl")
            .args(["-sf", url])
            .output()
            .await
            .unwrap();
        out.status.success().then_some(out.stdout)
    }
}
