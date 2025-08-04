use clap::Parser;
use std::fs;
use std::path::Path;
use tera::{Context, Tera};

#[derive(Parser)]
#[command(name = "obtaxfiller")]
#[command(about = "Generate taxonomy markdown files from class, family, genus, and species")]
struct Args {
    /// Taxonomy path in slash-delimited format: order/family/genus/species (e.g., "rosales/rosaceae/prunus/salicina")
    /// If provided, this takes precedence over individual arguments
    #[arg(short, long)]
    taxonomy: Option<String>,

    /// Class name (optional if family is not specified)
    #[arg(short, long)]
    class: Option<String>,

    /// Family name (optional if genus is not specified)
    #[arg(short, long)]
    family: Option<String>,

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

    // Parse taxonomy from slash-delimited format if provided
    let (class, family, genus, species) = if let Some(ref taxonomy_path) = args.taxonomy {
        parse_taxonomy_path(taxonomy_path)?
    } else {
        (args.class, args.family, args.genus, args.species)
    };

    // Validate arguments: hierarchical taxonomy requirements
    if species.is_some() && genus.is_none() {
        eprintln!("Error: If species is provided, genus must also be provided.");
        std::process::exit(1);
    }
    if genus.is_some() && family.is_none() {
        eprintln!("Error: If genus is provided, family must also be provided.");
        std::process::exit(1);
    }
    if family.is_some() && class.is_none() {
        eprintln!("Error: If family is provided, class must also be provided.");
        std::process::exit(1);
    }
    if class.is_none() {
        eprintln!("Error: At least class must be provided.");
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

    // Always generate class file (since class is required)
    let class_name = class.as_ref().unwrap();
    context.insert("class", class_name);

    generate_file(
        &tera,
        &context,
        "class.md",
        &format!("{}/{}_class.md", args.output, class_name.to_lowercase()),
    )?;
    println!("Generated: {}_class.md", class_name.to_lowercase());

    // Generate family file if family is provided
    if let Some(ref family_name) = family {
        context.insert("family", family_name as &str);

        generate_file(
            &tera,
            &context,
            "family.md",
            &format!("{}/{}_family.md", args.output, family_name.to_lowercase()),
        )?;
        println!("Generated: {}_family.md", family_name.to_lowercase());

        // Generate genus file if genus is provided
        if let Some(ref genus_name) = genus {
            context.insert("genus", genus_name as &str);

            generate_file(
                &tera,
                &context,
                "genus.md",
                &format!("{}/{}_genus.md", args.output, genus_name.to_lowercase()),
            )?;
            println!("Generated: {}_genus.md", genus_name.to_lowercase());

            // Generate species file if species is provided
            if let Some(ref species_name) = species {
                context.insert("species", species_name as &str);
                context.insert("full_name", &format!("{} {}", genus_name, species_name));

                generate_file(
                    &tera,
                    &context,
                    "species.md",
                    &format!(
                        "{}/{}_{}_species.md",
                        args.output,
                        genus_name.to_lowercase(),
                        species_name.to_lowercase()
                    ),
                )?;
                println!(
                    "Generated: {}_{}_species.md",
                    genus_name.to_lowercase(),
                    species_name.to_lowercase()
                );
            }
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

fn parse_taxonomy_path(
    path: &str,
) -> Result<
    (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ),
    Box<dyn std::error::Error>,
> {
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();

    if parts.is_empty() || (parts.len() == 1 && parts[0].is_empty()) {
        return Err("Taxonomy path cannot be empty".into());
    }

    let class = if parts.len() >= 1 && !parts[0].is_empty() {
        Some(parts[0].to_string())
    } else {
        None
    };

    let family = if parts.len() >= 2 && !parts[1].is_empty() {
        Some(parts[1].to_string())
    } else {
        None
    };

    let genus = if parts.len() >= 3 && !parts[2].is_empty() {
        Some(parts[2].to_string())
    } else {
        None
    };

    let species = if parts.len() >= 4 && !parts[3].is_empty() {
        Some(parts[3].to_string())
    } else {
        None
    };

    if parts.len() > 4 {
        eprintln!("Warning: Extra taxonomy levels beyond species are ignored");
    }

    Ok((class, family, genus, species))
}

fn create_default_templates() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all("templates")?;

    // Class template
    let class_template = r#"# Class: {{ class }}

## Overview
This document contains information about the **{{ class }}** class.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: {{ class }}

## Description
[Describe the class {{ class }} here]

## Characteristics
- [Characteristic 1]
- [Characteristic 2]
- [Characteristic 3]

## Notable Families
{% if family -%}
- {{ family }}
{% endif -%}
- [Other families in the class]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Family template
    let family_template = r#"# Family: {{ family }}

## Overview
This document contains information about the **{{ family }}** family.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: {{ class }}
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
- **Class**: {{ class }}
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
- **Class**: {{ class }}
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
    fs::write("templates/class.md", class_template)?;
    fs::write("templates/family.md", family_template)?;
    fs::write("templates/genus.md", genus_template)?;
    fs::write("templates/species.md", species_template)?;

    println!("Created default templates in 'templates/' directory");

    Ok(())
}
