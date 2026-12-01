# A Fluent Builder For Schema.org Types And ld+json Generator

[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/schema-org-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/schema-org-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/schema-org-rust/blob/main/LICENSE.md)

Build Schema.org entities with a fluent API and render them as JSON-LD.

```rust
use spatie_schema_org::{JsonLd, Schema};

let mut business = Schema::local_business();
business
    .name("Spatie")
    .email("info@spatie.be")
    .contact_point(Schema::contact_point().area_served("Worldwide"));

assert_eq!(business.to_value()["contactPoint"]["areaServed"], "Worldwide");
println!("{}", business.to_script());
```

## Support us

[<img src="https://spatie.be/github-ad-image/schema-org-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/schema-org-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/schema-org-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-schema-org
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/schema-org-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/schema-org-rust/blob/main/LICENSE.md).
