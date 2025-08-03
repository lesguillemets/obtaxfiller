use clap::Parser;
use std::fs;
use std::path::Path;
use tera::{Context, Tera};

#[derive(Parser)]
#[command(name = "obtaxfiller")]
#[command(about = "Generate taxonomy markdown files from family, genus, and species")]
struct Args {
    /// Family name
    #[arg(short, long)]
    family: String,

    /// Genus name (optional if species is not specified)
    #[arg(short, long)]
    genus: Option<String>,

    /// Species name (optional)
    #[arg(short, long)]
    species: Option<String>,

    /// Output directory (default: current directory)
    #[arg(short, long, default_value = ".")]
    output: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Validate arguments: if species is provided, genus must also be provided
    if args.species.is_some() && args.genus.is_none() {
        eprintln!("Error: If species is provided, genus must also be provided.");
        std::process::exit(1);
    }

    // Create output directory if it doesn't exist
    fs::create_dir_all(&args.output)?;

    // Initialize Tera templating engine
    let mut tera = Tera::new("templates/**/*")?;

    // If templates directory doesn't exist, create default templates
    if !Path::new("templates").exists() {
        create_default_templates()?;
        tera = Tera::new("templates/**/*")?;
    }

    // Create context with the taxonomy data
    let mut context = Context::new();
    context.insert("family", &args.family);

    // Always generate family file
    generate_file(
        &tera,
        &context,
        "family.md",
        &format!("{}/{}_family.md", args.output, args.family.to_lowercase()),
    )?;
    println!("Generated: {}_family.md", args.family.to_lowercase());

    // Generate genus file if genus is provided
    if let Some(ref genus) = args.genus {
        context.insert("genus", genus);

        generate_file(
            &tera,
            &context,
            "genus.md",
            &format!("{}/{}_genus.md", args.output, genus.to_lowercase()),
        )?;
        println!("Generated: {}_genus.md", genus.to_lowercase());

        // Generate species file if species is provided
        if let Some(ref species) = args.species {
            context.insert("species", species);
            context.insert("full_name", &format!("{} {}", genus, species));

            generate_file(
                &tera,
                &context,
                "species.md",
                &format!(
                    "{}/{}_{}_species.md",
                    args.output,
                    genus.to_lowercase(),
                    species.to_lowercase()
                ),
            )?;
            println!(
                "Generated: {}_{}_species.md",
                genus.to_lowercase(),
                species.to_lowercase()
            );
        }
    }

    println!(
        "All taxonomy files generated successfully in '{}'",
        args.output
    );

    Ok(())
}

fn generate_file(
    tera: &Tera,
    context: &Context,
    template_name: &str,
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let content = tera.render(template_name, context)?;
    fs::write(output_path, content)?;
    Ok(())
}

fn create_default_templates() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all("templates")?;

    // Family template
    let family_template = r#"# Family: {{ family }}

## Overview
This document contains information about the **{{ family }}** family.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: [To be filled]
- **Order**: [To be filled]
- **Family**: {{ family }}

## Description
[Describe the family {{ family }} here]

## Characteristics
- [Characteristic 1]
- [Characteristic 2]
- [Characteristic 3]

## Notable Genera
{% if genus -%}
- {{ genus }}
{% endif -%}
- [Other genera in the family]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Genus template
    let genus_template = r#"# Genus: {{ genus }}

## Overview
This document contains information about the **{{ genus }}** genus within the {{ family }} family.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: [To be filled]
- **Order**: [To be filled]
- **Family**: {{ family }}
- **Genus**: {{ genus }}

## Description
[Describe the genus {{ genus }} here]

## Characteristics
- [Characteristic 1]
- [Characteristic 2]
- [Characteristic 3]

## Notable Species
{% if full_name -%}
- {{ full_name }}
{% endif -%}
- [Other species in the genus]

## Distribution
[Geographic distribution of {{ genus }}]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Species template
    let species_template = r#"# Species: {{ full_name }}

## Overview
This document contains information about **{{ full_name }}** ({{ genus }} {{ species }}).

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: [To be filled]
- **Order**: [To be filled]
- **Family**: {{ family }}
- **Genus**: {{ genus }}
- **Species**: {{ species }}

## Binomial Name
*{{ full_name }}*

## Description
[Describe {{ full_name }} here]

## Physical Characteristics
- [Physical trait 1]
- [Physical trait 2]
- [Physical trait 3]

## Habitat
[Describe the habitat of {{ full_name }}]

## Behavior
[Describe behavioral patterns]

## Distribution
[Geographic distribution]

## Conservation Status
[Conservation status if applicable]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Write template files
    fs::write("templates/family.md", family_template)?;
    fs::write("templates/genus.md", genus_template)?;
    fs::write("templates/species.md", species_template)?;

    println!("Created default templates in 'templates/' directory");

    Ok(())
}
