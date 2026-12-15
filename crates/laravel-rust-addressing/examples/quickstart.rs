//! Country lookup, address formatting, and validation with synthetic address data.

use laravel_rust_addressing::core::{Address, DefaultFormatOptions, PostalLabelFormatOptions};
use laravel_rust_addressing::{Addressing, PostalCodeRule};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addressing = Addressing::new();
    let belgium = addressing.country_or_fail("be")?;
    println!("{} ({})", belgium.name(), belgium.country_code());

    let address = Address::default()
        .with_country_code(belgium.country_code())
        .with_given_name("Jane")
        .with_family_name("Van Placeholder")
        .with_address_line1("99 Example Street")
        .with_postal_code("1000")
        .with_locality("Brussels");

    let mut display = DefaultFormatOptions::default();
    display.html = false;
    println!(
        "Display address\n{}",
        addressing.default_formatter().format(&address, &display)?
    );

    let mut label = PostalLabelFormatOptions::default();
    label.origin_country = "US".into();
    println!(
        "\nPostal label\n{}",
        addressing.postal_label_formatter().format(&address, &label)?
    );

    let california = addressing
        .country_or_fail("US")?
        .administrative_area_or_fail("CA")?;
    println!("\n{} ({})", california.name(), california.code());
    println!(
        "Belgian postal code {} is valid: {}",
        address.postal_code(),
        PostalCodeRule::new().passes(
            &addressing,
            address.postal_code(),
            Some(belgium.country_code()),
            None
        ),
    );
    Ok(())
}
