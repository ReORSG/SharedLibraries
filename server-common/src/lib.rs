//! HTTP/2 transport policy. Applications read PEM data asynchronously and supply it here.
#![forbid(unsafe_code)]

use rustls::crypto::CryptoProvider;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use rustls::{ClientConfig, RootCertStore, ServerConfig, ServerConnection};
use std::io;
use std::sync::Arc;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
const HTTP2: &[u8] = b"h2";

/// Supply the application's provider explicitly, even if multiple rustls backends are linked.
pub struct TlsIdentity {
    chain: Vec<CertificateDer<'static>>,
    key: PrivateKeyDer<'static>,
}

fn certificates(pem: &[u8]) -> Result<Vec<CertificateDer<'static>>, Error> {
    let chain = CertificateDer::pem_slice_iter(pem).collect::<Result<Vec<_>, _>>()?;
    if chain.is_empty() {
        return Err("empty certificate chain".into());
    }
    Ok(chain)
}

fn trusted_roots(pem: &[u8]) -> Result<RootCertStore, Error> {
    let mut roots = RootCertStore::empty();
    for certificate in certificates(pem)? {
        roots.add(certificate)?;
    }
    Ok(roots)
}

impl TlsIdentity {
    pub fn from_pem(chain: &[u8], key: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            chain: certificates(chain)?,
            key: PrivateKeyDer::from_pem_slice(key)?,
        })
    }

    /// Only the internet-facing public API terminates TLS without a client certificate.
    pub fn public_server(self, provider: Arc<CryptoProvider>) -> Result<ServerConfig, Error> {
        self.server(None, provider)
    }

    pub fn internal_server(
        self,
        client_ca: &[u8],
        provider: Arc<CryptoProvider>,
    ) -> Result<ServerConfig, Error> {
        self.server(Some(trusted_roots(client_ca)?), provider)
    }

    fn server(
        self,
        roots: Option<RootCertStore>,
        provider: Arc<CryptoProvider>,
    ) -> Result<ServerConfig, Error> {
        let builder = ServerConfig::builder_with_provider(provider.clone())
            .with_protocol_versions(&[&rustls::version::TLS13])?;
        let builder = match roots {
            Some(roots) => {
                let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(
                    Arc::new(roots),
                    provider,
                )
                .build()?;
                builder.with_client_cert_verifier(verifier)
            }
            None => builder.with_no_client_auth(),
        };
        let mut config = builder.with_single_cert(self.chain, self.key)?;
        config.alpn_protocols = vec![HTTP2.to_vec()];
        Ok(config)
    }

    /// Private traffic uses the configured CA exclusively.
    pub fn internal_client(
        self,
        server_ca: &[u8],
        provider: Arc<CryptoProvider>,
    ) -> Result<ClientConfig, Error> {
        let mut config = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_root_certificates(trusted_roots(server_ca)?)
            .with_client_auth_cert(self.chain, self.key)?;
        config.alpn_protocols = vec![HTTP2.to_vec()];
        Ok(config)
    }
}

/// ALPN advertisement alone does not reject a peer that omits the extension.
pub fn require_h2(protocol: Option<&[u8]>) -> io::Result<()> {
    if protocol != Some(HTTP2) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "HTTP/2 required",
        ));
    }
    Ok(())
}

/// The application owns role definitions and decides which RPCs a role may invoke.
pub struct PeerPins<T>(Vec<(CertificateDer<'static>, T)>);

impl<T> PeerPins<T> {
    pub fn new(
        entries: impl IntoIterator<Item = (CertificateDer<'static>, T)>,
    ) -> Result<Self, Error> {
        let mut pins = Vec::new();
        for (cert, identity) in entries {
            if cert.is_empty() || pins.iter().any(|(pin, _)| pin == &cert) {
                return Err("empty or duplicate peer certificate".into());
            }
            pins.push((cert, identity));
        }
        if pins.is_empty() {
            return Err("empty peer allowlist".into());
        }
        Ok(Self(pins))
    }

    /// Resolve the leaf only after rustls verifies the chain and proof of possession.
    pub fn authenticated_peer(&self, connection: &ServerConnection) -> io::Result<&T> {
        if connection.is_handshaking() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "incomplete TLS handshake",
            ));
        }
        require_h2(connection.alpn_protocol())?;
        self.lookup(connection.peer_certificates())
    }

    fn lookup(&self, chain: Option<&[CertificateDer<'_>]>) -> io::Result<&T> {
        let peer = chain.and_then(|certs| certs.first());
        self.0
            .iter()
            .find(|(pin, _)| Some(pin) == peer)
            .map(|(_, identity)| identity)
            .ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, "unrecognized peer"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_alpn_does_not_fall_back_to_http1() {
        assert!(require_h2(None).is_err());
        assert!(require_h2(Some(b"http/1.1")).is_err());
        assert!(require_h2(Some(b"h2")).is_ok());
    }

    #[test]
    fn malformed_configuration_fails_closed() {
        assert!(trusted_roots(b"").is_err());
        assert!(
            trusted_roots(b"-----BEGIN CERTIFICATE-----\nAA==\n-----END CERTIFICATE-----").is_err()
        );
        assert!(TlsIdentity::from_pem(b"invalid", b"").is_err());
        assert!(PeerPins::<()>::new([]).is_err());
        let cert = CertificateDer::from(vec![1]);
        assert!(PeerPins::new([(cert.clone(), "one"), (cert, "two")]).is_err());
    }

    #[test]
    fn only_the_leaf_may_identify_a_peer() -> Result<(), Error> {
        let leaf = CertificateDer::from(vec![1]);
        let other = CertificateDer::from(vec![2]);
        let peers = PeerPins::new([(leaf.clone(), "coordinator")])?;
        assert!(peers.lookup(None).is_err());
        assert!(peers.lookup(Some(&[])).is_err());
        assert!(peers.lookup(Some(&[other.clone(), leaf.clone()])).is_err());
        assert_eq!(*peers.lookup(Some(&[leaf, other]))?, "coordinator");
        Ok(())
    }
}
