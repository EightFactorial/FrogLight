//! TODO

use std::{
    fmt::{self, Debug, Display},
    io,
    net::{SocketAddr, TcpStream, UdpSocket},
    ops::{Deref, DerefMut},
    pin::Pin,
    task::{Context, Poll},
    time::Duration,
};

use async_io::{Async, Timer};
use async_trait::async_trait;
use futures_lite::{AsyncRead, AsyncWrite, future::or, ready};
pub use hickory_resolver::{
    Resolver as HickoryResolver,
    config::{ResolverConfig as HickoryConfig, ResolverOpts as HickoryOpts},
    system_conf::read_system_conf,
};
use hickory_resolver::{
    config::{CLOUDFLARE, GOOGLE, QUAD9},
    net::{
        NetError,
        runtime::{DnsTcpStream, DnsUdpSocket, RuntimeProvider, Spawn, Time},
    },
};
use socket2::{Domain, Protocol, SockAddr, Socket, Type};

/// A [`NetworkResolver`](crate::resolver::NetworkResolver) implementation using
/// [`hickory_resolver`].
#[derive(Clone)]
pub struct Resolver(HickoryResolver<DnsExecutor>);

impl Default for Resolver {
    #[inline]
    fn default() -> Self { Self::new_system_or_cloudflare() }
}

impl Resolver {
    /// Creates a new [`Resolver`] using the system configuration.
    ///
    /// # Errors
    ///
    /// Returns an error if the system configuration cannot be read or parsed.
    pub fn new_system() -> Result<Self, NetError> {
        let (config, opts) = read_system_conf()?;
        Self::new_with_config(config, Some(opts))
    }

    /// Creates a new [`Resolver`] using the system configuration,
    /// or fallback to Cloudflare's public DNS servers.
    ///
    /// Uses Cloudflare's public DNS servers, see [`CLOUDFLARE`] for more
    /// details.
    #[must_use]
    #[allow(clippy::used_underscore_binding, reason = "Used conditionally")]
    pub fn new_system_or_cloudflare() -> Self {
        Self::new_system().unwrap_or_else(|_err| {
            #[cfg(feature = "tracing")]
            tracing::warn!(target: "froglight_api::resolver", "Failed to read system configuration: {_err}. Falling back to Cloudflare's public DNS servers.");
            Self::new_cloudflare()
        })
    }

    /// Creates a new [`Resolver`].
    ///
    /// Uses Cloudflare's public DNS servers, see [`CLOUDFLARE`] for more
    /// details.
    ///
    /// See [`Resolver::new_with_config`] to create a resolver with a custom
    /// configuration.
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "The defaults should never panic")]
    pub fn new_cloudflare() -> Self {
        Self::new_with_config(HickoryConfig::udp_and_tcp(&CLOUDFLARE), None)
            .expect("Failed to build Resolver with Cloudflare configuration?!")
    }

    /// Creates a new [`Resolver`].
    ///
    /// Uses Google's public DNS servers, see [`GOOGLE`] for more details.
    ///
    /// See [`Resolver::new_with_config`] to create a resolver with a custom
    /// configuration.
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "The defaults should never panic")]
    pub fn new_google() -> Self {
        Self::new_with_config(HickoryConfig::udp_and_tcp(&GOOGLE), None)
            .expect("Failed to build Resolver with Google configuration?!")
    }

    /// Creates a new [`Resolver`].
    ///
    /// Uses Quad9's public DNS servers, see [`QUAD9`] for more details.
    ///
    /// See [`Resolver::new_with_config`] to create a resolver with a custom
    /// configuration.
    #[must_use]
    #[expect(clippy::missing_panics_doc, reason = "The defaults should never panic")]
    pub fn new_quad9() -> Self {
        Self::new_with_config(HickoryConfig::udp_and_tcp(&QUAD9), None)
            .expect("Failed to build Resolver with Quad9 configuration?!")
    }

    /// Creates a new [`Resolver`] from a [`HickoryConfig`] and optional
    /// [`HickoryOpts`].
    ///
    /// # Errors
    ///
    /// Returns an error if the resolver fails to build.
    pub fn new_with_config(
        config: HickoryConfig,
        opts: Option<HickoryOpts>,
    ) -> Result<Self, NetError> {
        #[cfg(feature = "tracing")]
        tracing::debug!(target: "froglight_api::resolver", "Building resolver using: {:?}", config.name_servers.iter().map(|ns| ns.ip).collect::<Vec<_>>());

        let mut builder = HickoryResolver::builder_with_config(config, DnsExecutor);
        if let Some(opts) = opts {
            builder = builder.with_options(opts);
        }

        builder.build().map(Self::new_from_resolver)
    }

    /// Creates a new [`Resolver`] from a [`Resolver`].
    #[inline]
    #[must_use]
    pub const fn new_from_resolver(resolver: HickoryResolver<DnsExecutor>) -> Self {
        Self(resolver)
    }

    /// Returns a reference to the inner [`Resolver`].
    #[inline]
    #[must_use]
    pub const fn as_resolver(&self) -> &HickoryResolver<DnsExecutor> { &self.0 }

    /// Returns a mutable reference to the inner [`Resolver`].
    #[inline]
    #[must_use]
    pub const fn as_resolver_mut(&mut self) -> &mut HickoryResolver<DnsExecutor> { &mut self.0 }
}

impl Debug for Resolver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Resolver").finish_non_exhaustive()
    }
}

impl Deref for Resolver {
    type Target = HickoryResolver<DnsExecutor>;

    #[inline]
    fn deref(&self) -> &Self::Target { &self.0 }
}
impl DerefMut for Resolver {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

// -------------------------------------------------------------------------------------------------

/// A [`DnsExecutor`], [`Spawn`], and [`RuntimeProvider`] for DNS operations.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DnsExecutor;

impl Spawn for DnsExecutor {
    fn spawn_bg(&mut self, future: impl Future<Output = ()> + Send + 'static) {
        #[cfg(feature = "bevy")]
        bevy_tasks::IoTaskPool::get().spawn(future).detach();
        #[cfg(not(feature = "bevy"))]
        blocking::unblock(|| async_io::block_on(future)).detach();
    }
}

impl RuntimeProvider for DnsExecutor {
    type Handle = DnsExecutor;
    type Tcp = TcpStreamWrap;
    type Timer = DnsTimer;
    type Udp = UdpSocketWrap;

    fn create_handle(&self) -> Self::Handle { Self }

    fn connect_tcp(
        &self,
        server_addr: SocketAddr,
        bind_addr: Option<SocketAddr>,
        timeout: Option<Duration>,
    ) -> Pin<Box<dyn Send + Future<Output = io::Result<Self::Tcp>>>> {
        Box::pin(async move {
            #[cfg(feature = "tracing")]
            if let Some(bind_addr) = bind_addr.as_ref() {
                tracing::trace!(target: "froglight_api::resolver", "Creating TCP socket ({bind_addr} -> {server_addr})");
            } else {
                tracing::trace!(target: "froglight_api::resolver", "Creating TCP socket (None -> {server_addr})");
            }

            let socket =
                Socket::new(Domain::for_address(server_addr), Type::STREAM, Some(Protocol::TCP))?;

            socket.set_nonblocking(true)?;
            if let Some(bind_addr) = bind_addr {
                socket.bind(&SockAddr::from(bind_addr))?;
            }

            if let Some(timeout) = timeout {
                socket.connect_timeout(&SockAddr::from(server_addr), timeout)?;
            } else {
                socket.connect(&SockAddr::from(server_addr))?;
            }

            Ok(TcpStreamWrap { stream: Async::new(TcpStream::from(socket))? })
        })
    }

    fn bind_udp(
        &self,
        local_addr: SocketAddr,
        _: SocketAddr,
    ) -> Pin<Box<dyn Send + Future<Output = io::Result<Self::Udp>>>> {
        Box::pin(async move {
            #[cfg(feature = "tracing")]
            tracing::trace!(target: "froglight_api::resolver", "Creating UDP socket ({local_addr})");

            let socket =
                Socket::new(Domain::for_address(local_addr), Type::DGRAM, Some(Protocol::UDP))?;

            socket.set_nonblocking(true)?;
            socket.bind(&SockAddr::from(local_addr))?;

            Ok(UdpSocketWrap { socket: Async::new(UdpSocket::from(socket))? })
        })
    }
}

// -------------------------------------------------------------------------------------------------

/// A wrapper around [`Async<TcpStream>`] to implement [`DnsTcpStream`].
#[repr(transparent)]
pub struct TcpStreamWrap {
    /// The inner [`Async<TcpStream>`].
    pub stream: Async<TcpStream>,
}

/// A wrapper around [`Async<UdpSocket>`] to implement [`DnsUdpSocket`].
#[repr(transparent)]
pub struct UdpSocketWrap {
    /// The inner [`Async<UdpSocket>`].
    pub socket: Async<UdpSocket>,
}

impl DnsTcpStream for TcpStreamWrap {
    type Time = DnsTimer;
}

impl AsyncRead for TcpStreamWrap {
    #[inline]
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_read(cx, buf)
    }

    #[inline]
    fn poll_read_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &mut [io::IoSliceMut<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_read_vectored(cx, bufs)
    }
}

impl AsyncWrite for TcpStreamWrap {
    #[inline]
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_write(cx, buf)
    }

    #[inline]
    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().stream).poll_write_vectored(cx, bufs)
    }

    #[inline]
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_flush(cx)
    }

    #[inline]
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.get_mut().stream).poll_close(cx)
    }
}

#[async_trait]
impl DnsUdpSocket for UdpSocketWrap {
    type Time = DnsTimer;

    fn poll_recv_from(
        &self,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<(usize, SocketAddr)>> {
        ready!(self.socket.poll_readable(cx))?;
        Poll::Ready(self.socket.get_ref().recv_from(buf))
    }

    fn poll_send_to(
        &self,
        cx: &mut Context<'_>,
        buf: &[u8],
        target: SocketAddr,
    ) -> Poll<io::Result<usize>> {
        ready!(self.socket.poll_writable(cx))?;
        Poll::Ready(self.socket.get_ref().send_to(buf, target))
    }
}

// -------------------------------------------------------------------------------------------------

/// An implementation of [`Time`] using [`async_io::Timer`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DnsTimer;

/// An error indicating a timeout occurred.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeoutError;

#[async_trait]
impl Time for DnsTimer {
    #[inline]
    async fn delay_for(duration: Duration) { Timer::after(duration).await; }

    #[inline]
    async fn timeout<F: Future + Send + 'static>(
        duration: Duration,
        future: F,
    ) -> Result<F::Output, io::Error> {
        or(async { Ok(future.await) }, async {
            Timer::after(duration).await;
            Err(io::Error::new(io::ErrorKind::TimedOut, TimeoutError))
        })
        .await
    }
}

impl std::error::Error for TimeoutError {}
impl Display for TimeoutError {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { Debug::fmt(self, f) }
}
