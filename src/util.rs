use url::Url;

pub fn website_specific_config(
    website_url: &Url,
    mut website: spider::website::Website,
) -> spider::website::Website {
    if website_url.domain().is_some() {
        // Docs.rs seems to be picky. I wish they'd specify delays in they're robots.txt...
        // Oh well, just manually delaying here.
        if website_url.domain().unwrap() == "docs.rs" {
            website
                .configuration
                .with_retry(3)
                .with_delay(1000)
                .with_concurrency_limit(Some(2));
        }
    }
    website
}
