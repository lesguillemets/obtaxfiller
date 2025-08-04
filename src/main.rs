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
    // Japanese names for display in templates
    class_jp: Option<String>,
    family_jp: Option<String>,
    genus_jp: Option<String>,
    species_jp: Option<String>,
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
        let mut taxonomy = if let Some(ref taxonomy_path) = args.taxonomy {
            Self::from_path(taxonomy_path)?
        } else {
            TaxonomyLevels {
                class: args.class.clone(),
                family: args.family.clone(),
                genus: args.genus.clone(),
                species: args.species.clone(),
                class_jp: None,
                family_jp: None,
                genus_jp: None,
                species_jp: None,
            }
        };

        // Parse Japanese names if provided
        if let Some(ref japanese_text) = args.japanese {
            let japanese_parts = Self::parse_japanese(japanese_text)?;
            taxonomy.class_jp = japanese_parts.0;
            taxonomy.family_jp = japanese_parts.1;
            taxonomy.genus_jp = japanese_parts.2;
            taxonomy.species_jp = japanese_parts.3;
        }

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
            class_jp: None,
            family_jp: None,
            genus_jp: None,
            species_jp: None,
        })
    }

    fn parse_japanese(
        japanese_text: &str,
    ) -> Result<
        (
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        ),
        Box<dyn std::error::Error>,
    > {
        if japanese_text.is_empty() {
            return Err("Japanese taxonomy string cannot be empty".into());
        }

        // Find positions of the delimiter characters
        let moku_pos = japanese_text.find('目'); // order/class
        let ka_pos = japanese_text.find('科'); // family
        let zoku_pos = japanese_text.find('属'); // genus

        // Extract class (everything before 目)
        let class_jp = if let Some(pos) = moku_pos {
            if pos > 0 {
                Some(japanese_text[..pos].to_string())
            } else {
                None
            }
        } else {
            // If no 目 found, treat the whole string as class name
            Some(japanese_text.to_string())
        };

        // Extract family (between 目 and 科)
        let family_jp = if let (Some(moku_start), Some(ka_end)) = (moku_pos, ka_pos) {
            let start = moku_start + '目'.len_utf8();
            if start < ka_end && ka_end > moku_start {
                Some(japanese_text[start..ka_end].to_string())
            } else {
                None
            }
        } else {
            None
        };

        // Extract genus (between 科 and 属)
        let genus_jp = if let (Some(ka_start), Some(zoku_end)) = (ka_pos, zoku_pos) {
            let start = ka_start + '科'.len_utf8();
            if start < zoku_end && zoku_end > ka_start {
                Some(japanese_text[start..zoku_end].to_string())
            } else {
                None
            }
        } else {
            None
        };

        // Species would be after 属, but for now we don't extract it
        // since the Japanese format you provided doesn't include species
        let species_jp = None;

        println!("Parsed Japanese taxonomy:");
        if let Some(ref c) = class_jp {
            println!("  Class (目): {}", c);
        }
        if let Some(ref f) = family_jp {
            println!("  Family (科): {}", f);
        }
        if let Some(ref g) = genus_jp {
            println!("  Genus (属): {}", g);
        }

        Ok((class_jp, family_jp, genus_jp, species_jp))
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

    /// Japanese taxonomy string in format: バラ目バラ科スモモ属 (using 目, 科, 属 as delimiters)
    /// If provided, this takes precedence over other arguments
    #[arg(short, long)]
    japanese: Option<String>,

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

    // Generate class file (required)
    generate_class_file(tera, taxonomy, &mut context, output_dir)?;

    // Generate family file if available
    if taxonomy.family.is_some() {
        generate_family_file(tera, taxonomy, &mut context, output_dir)?;

        // Generate genus file if available
        if taxonomy.genus.is_some() {
            generate_genus_file(tera, taxonomy, &mut context, output_dir)?;

            // Generate species file if available
            if taxonomy.species.is_some() {
                generate_species_file(tera, taxonomy, &mut context, output_dir)?;
            }
        }
    }

    Ok(())
}

fn generate_class_file(
    tera: &Tera,
    taxonomy: &TaxonomyLevels,
    context: &mut Context,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let class_name = taxonomy.class.as_ref().unwrap(); // Safe because validation ensures class exists

    context.insert("class", class_name);
    if let Some(ref class_jp) = taxonomy.class_jp {
        context.insert("class_jp", class_jp);
    }

    let output_path = format!("{}/{}_class.md", output_dir, class_name.to_lowercase());
    generate_file(tera, context, "class.md", &output_path)?;
    println!("Generated: {}_class.md", class_name.to_lowercase());

    Ok(())
}

fn generate_family_file(
    tera: &Tera,
    taxonomy: &TaxonomyLevels,
    context: &mut Context,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let family_name = taxonomy.family.as_ref().unwrap();

    context.insert("family", family_name);
    if let Some(ref family_jp) = taxonomy.family_jp {
        context.insert("family_jp", family_jp);
    }

    let output_path = format!("{}/{}_family.md", output_dir, family_name.to_lowercase());
    generate_file(tera, context, "family.md", &output_path)?;
    println!("Generated: {}_family.md", family_name.to_lowercase());

    Ok(())
}

fn generate_genus_file(
    tera: &Tera,
    taxonomy: &TaxonomyLevels,
    context: &mut Context,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let genus_name = taxonomy.genus.as_ref().unwrap();

    context.insert("genus", genus_name);
    if let Some(ref genus_jp) = taxonomy.genus_jp {
        context.insert("genus_jp", genus_jp);
    }

    let output_path = format!("{}/{}_genus.md", output_dir, genus_name.to_lowercase());
    generate_file(tera, context, "genus.md", &output_path)?;
    println!("Generated: {}_genus.md", genus_name.to_lowercase());

    Ok(())
}

fn generate_species_file(
    tera: &Tera,
    taxonomy: &TaxonomyLevels,
    context: &mut Context,
    output_dir: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let genus_name = taxonomy.genus.as_ref().unwrap();
    let species_name = taxonomy.species.as_ref().unwrap();

    context.insert("species", species_name);
    if let Some(ref species_jp) = taxonomy.species_jp {
        context.insert("species_jp", species_jp);
    }

    let full_name = format!("{} {}", genus_name, species_name);
    context.insert("full_name", &full_name);

    let output_path = format!(
        "{}/{}_{}_species.md",
        output_dir,
        genus_name.to_lowercase(),
        species_name.to_lowercase()
    );
    generate_file(tera, context, "species.md", &output_path)?;
    println!(
        "Generated: {}_{}_species.md",
        genus_name.to_lowercase(),
        species_name.to_lowercase()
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

    // Class template
    let class_template = r#"# Class: {{ class }}{% if class_jp %} ({{ class_jp }}){% endif %}

## Overview
This document contains information about the **{{ class }}**{% if class_jp %} (**{{ class_jp }}**){% endif %} class.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: {{ class }}{% if class_jp %} ({{ class_jp }}){% endif %}

## Description
[Describe the class {{ class }}{% if class_jp %} ({{ class_jp }}){% endif %} here]

## Characteristics
- [Characteristic 1]
- [Characteristic 2]
- [Characteristic 3]

## Notable Families
{% if family -%}
- {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %}
{% endif -%}
- [Other families in the class]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Family template
    let family_template = r#"# Family: {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %}

## Overview
This document contains information about the **{{ family }}**{% if family_jp %} (**{{ family_jp }}**){% endif %} family.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: {{ class }}{% if class_jp %} ({{ class_jp }}){% endif %}
- **Order**: [To be filled]
- **Family**: {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %}

## Description
[Describe the family {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %} here]

## Characteristics
- [Characteristic 1]
- [Characteristic 2]
- [Characteristic 3]

## Notable Genera
{% if genus -%}
- {{ genus }}{% if genus_jp %} ({{ genus_jp }}){% endif %}
{% endif -%}
- [Other genera in the family]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Genus template
    let genus_template = r#"# Genus: {{ genus }}{% if genus_jp %} ({{ genus_jp }}){% endif %}

## Overview
This document contains information about the **{{ genus }}**{% if genus_jp %} (**{{ genus_jp }}**){% endif %} genus within the {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %} family.

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: {{ class }}{% if class_jp %} ({{ class_jp }}){% endif %}
- **Order**: [To be filled]
- **Family**: {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %}
- **Genus**: {{ genus }}{% if genus_jp %} ({{ genus_jp }}){% endif %}

## Description
[Describe the genus {{ genus }}{% if genus_jp %} ({{ genus_jp }}){% endif %} here]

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
[Geographic distribution of {{ genus }}{% if genus_jp %} ({{ genus_jp }}){% endif %}]

## References
- [Reference 1]
- [Reference 2]
"#;

    // Species template
    let species_template = r#"# Species: {{ full_name }}

## Overview
This document contains information about **{{ full_name }}** ({{ genus }}{% if genus_jp %} / {{ genus_jp }}{% endif %} {{ species }}{% if species_jp %} / {{ species_jp }}{% endif %}).

## Taxonomy
- **Kingdom**: [To be filled]
- **Phylum**: [To be filled]
- **Class**: {{ class }}{% if class_jp %} ({{ class_jp }}){% endif %}
- **Order**: [To be filled]
- **Family**: {{ family }}{% if family_jp %} ({{ family_jp }}){% endif %}
- **Genus**: {{ genus }}{% if genus_jp %} ({{ genus_jp }}){% endif %}
- **Species**: {{ species }}{% if species_jp %} ({{ species_jp }}){% endif %}

## Binomial Name
*{{ full_name }}*

## Description
[Describe {{ full_name }} here]

## Physical Characteristics
- [Physical trait 1]
- [Physical trait 2]
- [Physical trait 3]

## Habitat
[Describe the habitat of {{ full_name }} here]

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
