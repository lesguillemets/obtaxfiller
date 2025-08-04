use clap::Parser;
use std::fs;
use std::path::Path;
use tera::{Context, Tera};

/// Custom error type for the application
#[derive(Debug)]
enum TaxonomyError {
    Validation(String),
    Parsing(String),
    IO(std::io::Error),
    Template(tera::Error),
}

impl std::fmt::Display for TaxonomyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TaxonomyError::Validation(msg) => write!(f, "Validation error: {}", msg),
            TaxonomyError::Parsing(msg) => write!(f, "Parsing error: {}", msg),
            TaxonomyError::IO(err) => write!(f, "IO error: {}", err),
            TaxonomyError::Template(err) => write!(f, "Template error: {}", err),
        }
    }
}

impl std::error::Error for TaxonomyError {}

impl From<std::io::Error> for TaxonomyError {
    fn from(err: std::io::Error) -> Self {
        TaxonomyError::IO(err)
    }
}

impl From<tera::Error> for TaxonomyError {
    fn from(err: tera::Error) -> Self {
        TaxonomyError::Template(err)
    }
}

impl From<String> for TaxonomyError {
    fn from(err: String) -> Self {
        TaxonomyError::Validation(err)
    }
}

impl From<&str> for TaxonomyError {
    fn from(err: &str) -> Self {
        TaxonomyError::Parsing(err.to_string())
    }
}

type Result<T> = std::result::Result<T, TaxonomyError>;

#[derive(Debug, Clone)]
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

/// Japanese taxonomy delimiter characters
#[derive(Debug, Clone, Copy)]
enum JapaneseDelimiter {
    Class,  // 目
    Family, // 科
    Genus,  // 属
}

impl JapaneseDelimiter {
    fn as_char(&self) -> char {
        match self {
            JapaneseDelimiter::Class => '目',
            JapaneseDelimiter::Family => '科',
            JapaneseDelimiter::Genus => '属',
        }
    }

    fn display_name(&self) -> &'static str {
        match self {
            JapaneseDelimiter::Class => "目",
            JapaneseDelimiter::Family => "科",
            JapaneseDelimiter::Genus => "属",
        }
    }
}

impl TaxonomyLevels {
    /// Creates an empty TaxonomyLevels with no Japanese names
    fn new() -> Self {
        Self {
            class: None,
            family: None,
            genus: None,
            species: None,
            class_jp: None,
            family_jp: None,
            genus_jp: None,
            species_jp: None,
        }
    }

    /// Creates TaxonomyLevels from individual Latin names
    fn from_latin_names(
        class: Option<String>,
        family: Option<String>,
        genus: Option<String>,
        species: Option<String>,
    ) -> Self {
        Self {
            class,
            family,
            genus,
            species,
            ..Self::new()
        }
    }

    /// Adds Japanese names to existing taxonomy
    fn with_japanese(mut self, japanese_text: &str) -> Result<Self> {
        let (class_jp, family_jp, genus_jp, species_jp) = Self::parse_japanese(japanese_text)?;
        self.class_jp = class_jp;
        self.family_jp = family_jp;
        self.genus_jp = genus_jp;
        self.species_jp = species_jp;
        Ok(self)
    }

    /// Validates that the taxonomy hierarchy is consistent
    fn validate(&self) -> Result<()> {
        let errors = [
            (
                self.species.is_some() && self.genus.is_none(),
                "If species is provided, genus must also be provided",
            ),
            (
                self.genus.is_some() && self.family.is_none(),
                "If genus is provided, family must also be provided",
            ),
            (
                self.family.is_some() && self.class.is_none(),
                "If family is provided, class must also be provided",
            ),
            (self.class.is_none(), "At least class must be provided"),
        ];

        for (condition, message) in errors {
            if condition {
                return Err(TaxonomyError::Validation(message.to_string()));
            }
        }

        Ok(())
    }

    fn from_args(args: &Args) -> Result<Self> {
        // Build base taxonomy from path or individual arguments
        let mut taxonomy = if let Some(ref taxonomy_path) = args.taxonomy {
            Self::from_path(taxonomy_path)?
        } else {
            Self::from_latin_names(
                args.class.clone(),
                args.family.clone(),
                args.genus.clone(),
                args.species.clone(),
            )
        };

        // Add Japanese names if provided
        if let Some(ref japanese_text) = args.japanese {
            taxonomy = taxonomy.with_japanese(japanese_text)?;
        }

        taxonomy.validate()?;
        Ok(taxonomy)
    }

    fn from_path(path: &str) -> Result<Self> {
        let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();

        if parts.is_empty() || (parts.len() == 1 && parts[0].is_empty()) {
            return Err("Taxonomy path cannot be empty".into());
        }

        if parts.len() > 4 {
            eprintln!("Warning: Extra taxonomy levels beyond species are ignored");
        }

        let get_part = |index: usize| -> Option<String> {
            parts
                .get(index)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
        };

        Ok(Self {
            class: get_part(0),
            family: get_part(1),
            genus: get_part(2),
            species: get_part(3),
            ..Self::new()
        })
    }

    fn parse_japanese(
        japanese_text: &str,
    ) -> Result<(
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    )> {
        if japanese_text.is_empty() {
            return Err("Japanese taxonomy string cannot be empty".into());
        }

        // Find positions of delimiter characters
        let moku_pos = japanese_text.find(JapaneseDelimiter::Class.as_char()); // order/class
        let ka_pos = japanese_text.find(JapaneseDelimiter::Family.as_char()); // family
        let zoku_pos = japanese_text.find(JapaneseDelimiter::Genus.as_char()); // genus

        // Extract class (everything before 目)
        let class_jp = Self::extract_japanese_segment(japanese_text, None, moku_pos);

        // Extract family (between 目 and 科)
        let family_jp = Self::extract_japanese_segment(japanese_text, moku_pos, ka_pos);

        // Extract genus (between 科 and 属)
        let genus_jp = Self::extract_japanese_segment(japanese_text, ka_pos, zoku_pos);

        // Species parsing could be added here in the future
        let species_jp = None;

        Self::print_parsed_japanese(&class_jp, &family_jp, &genus_jp);

        Ok((class_jp, family_jp, genus_jp, species_jp))
    }

    fn extract_japanese_segment(
        text: &str,
        start_delimiter_pos: Option<usize>,
        end_delimiter_pos: Option<usize>,
    ) -> Option<String> {
        match (start_delimiter_pos, end_delimiter_pos) {
            // Before first delimiter (class)
            (None, Some(end_pos)) if end_pos > 0 => Some(text[..end_pos].to_string()),
            // Between two delimiters
            (Some(start_pos), Some(end_pos)) if end_pos > start_pos => {
                let start = start_pos + Self::get_delimiter_byte_length(start_pos, text);
                if start < end_pos {
                    Some(text[start..end_pos].to_string())
                } else {
                    None
                }
            }
            // No delimiters found - treat whole string as class
            (None, None) => Some(text.to_string()),
            _ => None,
        }
    }

    fn get_delimiter_byte_length(pos: usize, text: &str) -> usize {
        // Get the character at position to determine its byte length
        text[pos..].chars().next().unwrap().len_utf8()
    }

    fn print_parsed_japanese(
        class_jp: &Option<String>,
        family_jp: &Option<String>,
        genus_jp: &Option<String>,
    ) {
        println!("Parsed Japanese taxonomy:");
        if let Some(c) = class_jp {
            println!("  Class (目): {}", c);
        }
        if let Some(f) = family_jp {
            println!("  Family (科): {}", f);
        }
        if let Some(g) = genus_jp {
            println!("  Genus (属): {}", g);
        }
    }
}

#[derive(Debug)]
enum TaxonomyLevel {
    Class,
    Family,
    Genus,
    Species,
}

impl TaxonomyLevel {
    fn template_name(&self) -> &'static str {
        match self {
            TaxonomyLevel::Class => "class.md",
            TaxonomyLevel::Family => "family.md",
            TaxonomyLevel::Genus => "genus.md",
            TaxonomyLevel::Species => "species.md",
        }
    }

    fn file_suffix(&self) -> &'static str {
        match self {
            TaxonomyLevel::Class => "_class.md",
            TaxonomyLevel::Family => "_family.md",
            TaxonomyLevel::Genus => "_genus.md",
            TaxonomyLevel::Species => "_species.md",
        }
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

fn main() -> Result<()> {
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

fn initialize_templates() -> Result<Tera> {
    let mut tera = Tera::new("templates/**/*")?;

    // If templates directory doesn't exist, create default templates
    if !Path::new("templates").exists() {
        create_default_templates()?;
        tera = Tera::new("templates/**/*")?;
    }

    Ok(tera)
}

fn generate_taxonomy_files(tera: &Tera, taxonomy: &TaxonomyLevels, output_dir: &str) -> Result<()> {
    let mut context = Context::new();

    // Add all available taxonomy data to context
    populate_context(&mut context, taxonomy);

    // Generate files based on available taxonomy levels
    let levels_to_generate = [
        (TaxonomyLevel::Class, taxonomy.class.as_ref()),
        (TaxonomyLevel::Family, taxonomy.family.as_ref()),
        (TaxonomyLevel::Genus, taxonomy.genus.as_ref()),
        (TaxonomyLevel::Species, taxonomy.species.as_ref()),
    ];

    for (level, name_opt) in levels_to_generate {
        if let Some(name) = name_opt {
            generate_level_file(tera, &context, &level, name, output_dir)?;
        }
    }

    Ok(())
}

fn populate_context(context: &mut Context, taxonomy: &TaxonomyLevels) {
    if let Some(class) = &taxonomy.class {
        context.insert("class", class);
        if let Some(class_jp) = &taxonomy.class_jp {
            context.insert("class_jp", class_jp);
        }
    }

    if let Some(family) = &taxonomy.family {
        context.insert("family", family);
        if let Some(family_jp) = &taxonomy.family_jp {
            context.insert("family_jp", family_jp);
        }
    }

    if let Some(genus) = &taxonomy.genus {
        context.insert("genus", genus);
        if let Some(genus_jp) = &taxonomy.genus_jp {
            context.insert("genus_jp", genus_jp);
        }
    }

    if let Some(species) = &taxonomy.species {
        context.insert("species", species);
        if let Some(species_jp) = &taxonomy.species_jp {
            context.insert("species_jp", species_jp);
        }
        // Add full binomial name for species
        if let Some(genus) = &taxonomy.genus {
            let full_name = format!("{} {}", genus, species);
            context.insert("full_name", &full_name);
        }
    }
}

fn generate_level_file(
    tera: &Tera,
    context: &Context,
    level: &TaxonomyLevel,
    name: &str,
    output_dir: &str,
) -> Result<()> {
    let filename = generate_filename(level, name, output_dir, context);
    let content = tera.render(level.template_name(), context)?;
    fs::write(&filename, content)?;

    let display_name = extract_display_name(&filename);
    println!("Generated: {}", display_name);
    Ok(())
}

fn generate_filename(
    level: &TaxonomyLevel,
    name: &str,
    output_dir: &str,
    context: &Context,
) -> String {
    match level {
        TaxonomyLevel::Species => {
            // For species, use genus_species format
            if let Some(genus) = context.get("genus") {
                if let Some(genus_str) = genus.as_str() {
                    format!(
                        "{output_dir}/{}_{}_species.md",
                        genus_str.to_lowercase(),
                        name.to_lowercase()
                    )
                } else {
                    format!(
                        "{output_dir}/{}{}",
                        name.to_lowercase(),
                        level.file_suffix()
                    )
                }
            } else {
                format!(
                    "{output_dir}/{}{}",
                    name.to_lowercase(),
                    level.file_suffix()
                )
            }
        }
        _ => format!(
            "{output_dir}/{}{}",
            name.to_lowercase(),
            level.file_suffix()
        ),
    }
}

fn extract_display_name(filename: &str) -> &str {
    filename.split('/').last().unwrap_or(filename)
}

/// Template section structure for reusable template building
struct TemplateSection {
    title: &'static str,
    content: &'static str,
}

impl TemplateSection {
    fn new(title: &'static str, content: &'static str) -> Self {
        Self { title, content }
    }
}

/// Template builder for creating consistent markdown templates
struct TemplateBuilder {
    title: String,
    sections: Vec<TemplateSection>,
}

impl TemplateBuilder {
    fn new(title: String) -> Self {
        Self {
            title,
            sections: Vec::new(),
        }
    }

    fn add_section(mut self, title: &'static str, content: &'static str) -> Self {
        self.sections.push(TemplateSection::new(title, content));
        self
    }

    fn build(self) -> String {
        let mut template = format!("# {}\n\n", self.title);

        for section in self.sections {
            template.push_str(&format!("## {}\n{}\n\n", section.title, section.content));
        }

        template.trim_end().to_string()
    }
}

fn create_default_templates() -> Result<()> {
    fs::create_dir_all("templates")?;

    let templates = [
        ("class.md", create_class_template()),
        ("family.md", create_family_template()),
        ("genus.md", create_genus_template()),
        ("species.md", create_species_template()),
    ];

    for (filename, content) in templates {
        fs::write(format!("templates/{}", filename), content)?;
    }

    println!("Created default templates in 'templates/' directory");
    Ok(())
}

fn create_class_template() -> String {
    TemplateBuilder::new("Class: {{{{ class }}}}{{%{{ if class_jp %}}}} ({{{{ class_jp }}}}){{%{{ endif %}}}}".to_string())
        .add_section("Overview", 
            "This document contains information about the **{{{{ class }}}}**{{%{{ if class_jp %}}}} (**{{{{ class_jp }}}}**){{%{{ endif %}}}} class.")
        .add_section("Taxonomy",
            "- **Kingdom**: [To be filled]\n- **Phylum**: [To be filled]\n- **Class**: {{{{ class }}}}{{%{{ if class_jp %}}}} ({{{{ class_jp }}}}){{%{{ endif %}}}}")
        .add_section("Description",
            "[Describe the class {{{{ class }}}}{{%{{ if class_jp %}}}} ({{{{ class_jp }}}}){{%{{ endif %}}}} here]")
        .add_section("Characteristics",
            "- [Characteristic 1]\n- [Characteristic 2]\n- [Characteristic 3]")
        .add_section("Notable Families",
            "{{%{{ if family -%}}}}\n- {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}}\n{{%{{ endif -%}}}}\n- [Other families in the class]")
        .add_section("References",
            "- [Reference 1]\n- [Reference 2]")
        .build()
}

fn create_family_template() -> String {
    TemplateBuilder::new("Family: {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}}".to_string())
        .add_section("Overview",
            "This document contains information about the **{{{{ family }}}}**{{%{{ if family_jp %}}}} (**{{{{ family_jp }}}}**){{%{{ endif %}}}} family.")
        .add_section("Taxonomy",
            "- **Kingdom**: [To be filled]\n- **Phylum**: [To be filled]\n- **Class**: {{{{ class }}}}{{%{{ if class_jp %}}}} ({{{{ class_jp }}}}){{%{{ endif %}}}}\n- **Order**: [To be filled]\n- **Family**: {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}}")
        .add_section("Description",
            "[Describe the family {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}} here]")
        .add_section("Characteristics",
            "- [Characteristic 1]\n- [Characteristic 2]\n- [Characteristic 3]")
        .add_section("Notable Genera",
            "{{%{{ if genus -%}}}}\n- {{{{ genus }}}}{{%{{ if genus_jp %}}}} ({{{{ genus_jp }}}}){{%{{ endif %}}}}\n{{%{{ endif -%}}}}\n- [Other genera in the family]")
        .add_section("References",
            "- [Reference 1]\n- [Reference 2]")
        .build()
}

fn create_genus_template() -> String {
    TemplateBuilder::new("Genus: {{{{ genus }}}}{{%{{ if genus_jp %}}}} ({{{{ genus_jp }}}}){{%{{ endif %}}}}".to_string())
        .add_section("Overview",
            "This document contains information about the **{{{{ genus }}}}**{{%{{ if genus_jp %}}}} (**{{{{ genus_jp }}}}**){{%{{ endif %}}}} genus within the {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}} family.")
        .add_section("Taxonomy",
            "- **Kingdom**: [To be filled]\n- **Phylum**: [To be filled]\n- **Class**: {{{{ class }}}}{{%{{ if class_jp %}}}} ({{{{ class_jp }}}}){{%{{ endif %}}}}\n- **Order**: [To be filled]\n- **Family**: {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}}\n- **Genus**: {{{{ genus }}}}{{%{{ if genus_jp %}}}} ({{{{ genus_jp }}}}){{%{{ endif %}}}}")
        .add_section("Description",
            "[Describe the genus {{{{ genus }}}}{{%{{ if genus_jp %}}}} ({{{{ genus_jp }}}}){{%{{ endif %}}}} here]")
        .add_section("Characteristics",
            "- [Characteristic 1]\n- [Characteristic 2]\n- [Characteristic 3]")
        .add_section("Notable Species",
            "{{%{{ if full_name -%}}}}\n- {{{{ full_name }}}}\n{{%{{ endif -%}}}}\n- [Other species in the genus]")
        .add_section("Distribution",
            "[Geographic distribution of {{{{ genus }}}}{{%{{ if genus_jp %}}}} ({{{{ genus_jp }}}}){{%{{ endif %}}}}]")
        .add_section("References",
            "- [Reference 1]\n- [Reference 2]")
        .build()
}

fn create_species_template() -> String {
    TemplateBuilder::new("Species: {{{{ full_name }}}}".to_string())
        .add_section("Overview",
            "This document contains information about **{{{{ full_name }}}}** ({{{{ genus }}}}{{%{{ if genus_jp %}}}} / {{{{ genus_jp }}}}{{%{{ endif %}}}} {{{{ species }}}}{{%{{ if species_jp %}}}} / {{{{ species_jp }}}}{{%{{ endif %}}}}).")
        .add_section("Taxonomy",
            "- **Kingdom**: [To be filled]\n- **Phylum**: [To be filled]\n- **Class**: {{{{ class }}}}{{%{{ if class_jp %}}}} ({{{{ class_jp }}}}){{%{{ endif %}}}}\n- **Order**: [To be filled]\n- **Family**: {{{{ family }}}}{{%{{ if family_jp %}}}} ({{{{ family_jp }}}}){{%{{ endif %}}}}\n- **Genus**: {{{{ genus }}}}{{%{{ if genus_jp %}}}} ({{{{ genus_jp }}}}){{%{{ endif %}}}}\n- **Species**: {{{{ species }}}}{{%{{ if species_jp %}}}} ({{{{ species_jp }}}}){{%{{ endif %}}}}")
        .add_section("Binomial Name",
            "*{{{{ full_name }}}}*")
        .add_section("Description",
            "[Describe {{{{ full_name }}}} here]")
        .add_section("Physical Characteristics",
            "- [Physical trait 1]\n- [Physical trait 2]\n- [Physical trait 3]")
        .add_section("Habitat",
            "[Describe the habitat of {{{{ full_name }}}} here]")
        .add_section("Behavior",
            "[Describe behavioral patterns]")
        .add_section("Distribution",
            "[Geographic distribution]")
        .add_section("Conservation Status",
            "[Conservation status if applicable]")
        .add_section("References",
            "- [Reference 1]\n- [Reference 2]")
        .build()
}
