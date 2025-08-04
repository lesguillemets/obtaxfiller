use clap::Parser;
use std::fs;
use std::path::Path;
use tera::{Context, Tera};

#[derive(Debug)]
struct TaxonomyLevels {
    class: Option<String>,
    family: Option<String>,
    genus: Option<String>,
    species: Option<String>,
}

impl TaxonomyLevels {
    fn validate(&self) -> Result<(), String> {
        if self.species.is_some() && self.genus.is_none() {
            return Err("If species is provided, genus must also be provided.".to_string());
        }
        if self.genus.is_some() && self.family.is_none() {
            return Err("If genus is provided, family must also be provided.".to_string());
        }
        if self.family.is_some() && self.class.is_none() {
            return Err("If family is provided, class must also be provided.".to_string());
        }
        if self.class.is_none() {
            return Err("At least class must be provided.".to_string());
        }
        Ok(())
    }

    fn from_args(args: &Args) -> Result<Self, Box<dyn std::error::Error>> {
        let taxonomy = if let Some(ref taxonomy_path) = args.taxonomy {
            Self::from_path(taxonomy_path)?
        } else {
            TaxonomyLevels {
                class: args.class.clone(),
                family: args.family.clone(),
                genus: args.genus.clone(),
                species: args.species.clone(),
            }
        };

        if let Err(e) = taxonomy.validate() {
            return Err(e.into());
        }
        Ok(taxonomy)
    }

    fn from_path(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();

        if parts.is_empty() || (parts.len() == 1 && parts[0].is_empty()) {
            return Err("Taxonomy path cannot be empty".into());
        }

        if parts.len() > 4 {
            eprintln!("Warning: Extra taxonomy levels beyond species are ignored");
        }

        Ok(TaxonomyLevels {
            class: parts
                .get(0)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            family: parts
                .get(1)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            genus: parts
                .get(2)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
            species: parts
                .get(3)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string()),
        })
    }
}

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
    let taxonomy = TaxonomyLevels::from_args(&args)?;

    // Create output directory if it doesn't exist
    fs::create_dir_all(&args.output)?;

    // Initialize templates
    let tera = initialize_templates()?;

    // Generate files based on taxonomy levels
    generate_taxonomy_files(&tera, &taxonomy, &args.output)?;

    println!(
        "All taxonomy files generated successfully in '{}'",
        args.output
    );

    Ok(())
}

fn initialize_templates() -> Result<Tera, Box<dyn std::error::Error>> {
    let mut tera = Tera::new("templates/**/*")?;

    // If templates directory doesn't exist, create default templates
    if !Path::new("templates").exists() {
        create_default_templates()?;
        tera = Tera::new("templates/**/*")?;
    }

    Ok(tera)
}

fn generate_taxonomy_files(
    tera: &Tera,
    taxonomy: &TaxonomyLevels,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut context = Context::new();

    // Always generate class file (since class is required)
    if let Some(ref class_name) = taxonomy.class {
        context.insert("class", class_name);

        let output_path = format!("{}/{}_class.md", output_dir, class_name.to_lowercase());
        generate_file(tera, &context, "class.md", &output_path)?;
        println!("Generated: {}_class.md", class_name.to_lowercase());

        // Generate family file if family is provided
        if let Some(ref family_name) = taxonomy.family {
            context.insert("family", family_name);

            let output_path = format!("{}/{}_family.md", output_dir, family_name.to_lowercase());
            generate_file(tera, &context, "family.md", &output_path)?;
            println!("Generated: {}_family.md", family_name.to_lowercase());

            // Generate genus file if genus is provided
            if let Some(ref genus_name) = taxonomy.genus {
                context.insert("genus", genus_name);

                let output_path = format!("{}/{}_genus.md", output_dir, genus_name.to_lowercase());
                generate_file(tera, &context, "genus.md", &output_path)?;
                println!("Generated: {}_genus.md", genus_name.to_lowercase());

                // Generate species file if species is provided
                if let Some(ref species_name) = taxonomy.species {
                    context.insert("species", species_name);
                    let full_name = format!("{} {}", genus_name, species_name);
                    context.insert("full_name", &full_name);

                    let output_path = format!(
                        "{}/{}_{}_species.md",
                        output_dir,
                        genus_name.to_lowercase(),
                        species_name.to_lowercase()
                    );
                    generate_file(tera, &context, "species.md", &output_path)?;
                    println!(
                        "Generated: {}_{}_species.md",
                        genus_name.to_lowercase(),
                        species_name.to_lowercase()
                    );
                }
            }
        }
    }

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
