use std::fmt::format;

use caramelo::{
    expect,
    matchers::{eq, err, falsy, truthy},
};
use deboa::{
    Client, HttpClient, InnerClient, TestResult,
    cert::{Certificate, Identity},
    conn::HttpConnectionPool,
    dns::DnsResolver,
    request::{DeboaRequest, FetchWith as _, IntoRequest},
    response::DeboaResponse,
};
use easyhttpmock::{
    EasyHttpMock,
    matchers::{method, path},
    mock::{AsyncMatcherExt, Mock, StatusCodeExt, given},
    server::ServerAdapter,
};
use http::{StatusCode, Version, header::ACCEPT_ENCODING};

pub async fn test_get_http<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
    S: ServerAdapter,
{
    let mock = Mock::of(
        given(method("GET").and(path("/posts/1"))).will_return(
            StatusCode::OK
                .respond()
                .with_body(b"Hello World!"),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let request = DeboaRequest::get(server.url("/posts/1"))?
        .version(protocol_version)
        .build()?;
    let response: DeboaResponse = client
        .execute(request)
        .await?;

    expect(response.status()).to_be(eq(StatusCode::OK));

    server
        .stop()
        .await?;

    Ok(())
}

pub async fn test_get_multiple<I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
{
    let sites = [
        ("https://uol.com", StatusCode::MOVED_PERMANENTLY),
        ("https://www.google.com", StatusCode::OK),
        ("https://apple.com", StatusCode::MOVED_PERMANENTLY),
    ];

    for (site, expected_code) in sites {
        println!("Testing with site: {}", site);

        let request = DeboaRequest::get(site)?
            .version(protocol_version)
            .build()?;
        let response: DeboaResponse = client
            .execute(request)
            .await?;

        expect(response.status()).to_be(eq(expected_code));
        expect(
            response
                .bytes()
                .await?
                .is_empty(),
        )
        .to_be(falsy());
    }

    Ok(())
}

pub async fn test_skip_cert_verification<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: http::Version,
    skip: bool,
) -> TestResult<()>
where
    I: Identity + Send + Clone + 'static,
    C: Certificate + Send + Clone + 'static,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send + Default + 'static,
    R: DnsResolver + Send + Default + 'static,
    S: ServerAdapter + 'static,
{
    let mock = Mock::of(
        given(method("GET").and(path("/posts/1"))).will_return(
            StatusCode::OK
                .respond()
                .with_body(b"Hello World!"),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let request = DeboaRequest::get(server.url("/posts/1"))?
        .version(protocol_version)
        .build()?;
    let response = client
        .execute(request)
        .await;

    if skip {
        expect(response?.status()).to_be(eq(StatusCode::OK));
    } else {
        expect(response).to_be(err());
    }

    server
        .stop()
        .await?;

    Ok(())
}

pub async fn test_get_http_mutual_authentication<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send + Default,
    R: DnsResolver + Send + Default,
    S: ServerAdapter,
{
    let mock = Mock::of(
        given(method("GET").and(path("/posts/1"))).will_return(
            StatusCode::OK
                .respond()
                .with_body(b"Hello World!"),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let request = DeboaRequest::get(server.url("/posts/1"))?
        .version(protocol_version)
        .build()?;
    let response = client
        .execute(request)
        .await;

    expect(response?.status()).to_be(eq(StatusCode::OK));

    server
        .stop()
        .await?;

    Ok(())
}

pub async fn test_get_not_found<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
    S: ServerAdapter,
{
    let mock = Mock::of(
        given(method("GET").and(path("/posts/1"))).will_return(
            StatusCode::NOT_FOUND
                .respond()
                .with_body(b"Not found"),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let response = DeboaRequest::get(server.url("/asasa/posts/1ddd"))?
        .version(protocol_version)
        .send_with(client)
        .await?;
    expect(response.status()).to_be(eq(StatusCode::NOT_FOUND));

    server
        .stop()
        .await?;

    Ok(())
}

pub async fn test_get_invalid_server<I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
{
    let request = DeboaRequest::get("https://invalid-server.com/posts")?
        .version(protocol_version)
        .text("test")
        .build()?;
    let response: deboa::Result<DeboaResponse> = client
        .execute(request)
        .await;

    expect(response.is_err()).to_be(truthy());
    expect(response).to_be(err());

    Ok(())
}

pub async fn test_get_by_query<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
    S: ServerAdapter,
{
    let mock = Mock::of(
        given(method("GET").and(path("/comments/1"))).will_return(
            StatusCode::OK
                .respond()
                .with_body(b"My comment"),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let response = DeboaRequest::get(server.url("/comments/1"))?
        .version(protocol_version)
        .send_with(client)
        .await?;

    expect(response.status()).to_be(eq(StatusCode::OK));

    let comments = response
        .text()
        .await;

    expect(comments.is_ok()).to_be(truthy());
    expect(comments.unwrap()).to_be(eq("My comment"));

    server
        .stop()
        .await?;

    Ok(())
}

pub async fn test_try_into<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
    S: ServerAdapter,
{
    let mock = Mock::of(
        given(method("GET").and(path("/posts/1"))).will_return(
            StatusCode::OK
                .respond()
                .no_body(),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let first_post = (server.url("/posts/1"), protocol_version);
    let response = client
        .execute(first_post.into_request()?)
        .await?;
    expect(response.status()).to_be(eq(200));

    server
        .stop()
        .await?;

    Ok(())
}

pub async fn test_fetch_from_str<S, I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    server: &mut EasyHttpMock<S>,
    protocol_version: http::Version,
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
    S: ServerAdapter,
{
    let mock = Mock::of(
        given(method("GET").and(path("/posts/1"))).will_return(
            StatusCode::OK
                .respond()
                .no_body(),
        ),
    );

    server
        .register_mock(mock)
        .await?;

    let first_post = (server.url("/posts/1"), protocol_version);
    let response = first_post
        .fetch_with(client)
        .await?;
    expect(response.status()).to_be(eq(200));

    server
        .stop()
        .await?;

    Ok(())
}


pub async fn test_get_brotli_compressed<I, C, P, R>(
    client: &Client<InnerClient<I, C, P, R>>,
    endpoint: &str,
    encoding: &str
) -> TestResult<()>
where
    I: Identity + Send + Clone,
    C: Certificate + Send + Clone,
    P: HttpConnectionPool<Identity = I, Certificate = C> + Send,
    R: DnsResolver + Send,
{
    let request = DeboaRequest::get(format!("https://httpbin.io/{}", endpoint))?
        .header(ACCEPT_ENCODING, encoding)?
        .version(Version::HTTP_11)
        .build()?;
    let response = client.execute(request).await?;
    expect(response.status()).to_be(eq(StatusCode::OK));

    Ok(())
}