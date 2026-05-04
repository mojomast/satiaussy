use clap::{Parser, Subcommand};
use satia::{
    analyze, clamp10, render_json, render_text, ContextType, FoodContext, FoodItem, SafetyFlag,
    SensoryProfile,
};

#[derive(Parser)]
#[command(name = "satia")]
#[command(
    version,
    about = "Sensory-specific satiety meal variety and snack planning CLI"
)]
#[command(
    long_about = "Sensory-specific satiety planning with Satia: build a local, body-neutral sensory satisfaction map for meals, leftovers, snack shelves, grazing trays, and event spreads. It models monotony risk, bounded contrast, and variety-loop/grazing risk without calorie targets or diet prescriptions."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a meal/snack context from command-line item descriptions.
    Analyze {
        /// Planning title.
        #[arg(short, long, default_value = "Untitled plan")]
        title: String,
        /// Context type: meal, packed_lunch, snack_shelf, grazing_tray, leftovers, event_spread, road_trip.
        #[arg(short, long, default_value = "meal")]
        context: String,
        /// Food item as comma-separated key=value fields. Repeat for 5-15 items.
        /// Example: label=chips,role=snack,flavor=savory,texture=crunchy,temp=room,novelty=9,visibility=9,friction=1
        #[arg(short, long = "item")]
        items: Vec<String>,
        /// Safety boundary flag. Repeat as needed: eating_disorder, diabetes, allergy, choking, child_feeding, pregnancy, medical_diet.
        #[arg(long = "safety")]
        safety_flags: Vec<String>,
        /// Optional prior boredom score 0-10.
        #[arg(long)]
        boredom: Option<u8>,
        /// Optional prior satisfaction score 0-10.
        #[arg(long)]
        satisfaction: Option<u8>,
        /// Emit JSON instead of readable text.
        #[arg(long)]
        json: bool,
    },
    /// Run a built-in snack-shelf demonstration.
    Sample {
        /// Emit JSON instead of readable text.
        #[arg(long)]
        json: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.command.unwrap_or(Commands::Sample { json: false }) {
        Commands::Analyze {
            title,
            context,
            items,
            safety_flags,
            boredom,
            satisfaction,
            json,
        } => {
            let parsed_items = if items.is_empty() {
                sample_context().items
            } else {
                items.iter().map(|s| parse_item(s)).collect()
            };
            let flags = safety_flags
                .iter()
                .filter_map(|s| SafetyFlag::parse(s))
                .collect();
            let context = FoodContext {
                title,
                context_type: ContextType::parse(&context),
                participant_count: 1,
                items: parsed_items,
                safety_flags: flags,
                past_boredom: boredom.map(clamp10),
                past_satisfaction: satisfaction.map(clamp10),
            };
            let map = analyze(&context);
            if json {
                render_json(&map)
            } else {
                render_text(&map)
            }
        }
        Commands::Sample { json } => {
            let map = analyze(&sample_context());
            if json {
                render_json(&map)
            } else {
                render_text(&map)
            }
        }
    };
    print!("{}", result);
}

fn parse_item(raw: &str) -> FoodItem {
    let mut item = FoodItem::new("item", "optional", SensoryProfile::default());
    for part in raw.split(',') {
        let Some((key, value)) = part.split_once('=') else {
            continue;
        };
        let key = key.trim().to_lowercase();
        let value = value.trim();
        match key.as_str() {
            "label" | "name" => item.label = value.to_string(),
            "role" => item.role = value.to_string(),
            "unit" | "portion" | "portion_unit" => item.portion_unit = value.to_string(),
            "visibility" | "visible" => item.visibility = parse_u8(value, item.visibility),
            "friction" | "access" | "access_friction" => {
                item.access_friction = parse_u8(value, item.access_friction)
            }
            "reserve" => {
                item.reserve = matches!(
                    value.to_lowercase().as_str(),
                    "true" | "yes" | "1" | "reserve"
                )
            }
            "flavor" | "flavour" | "flavor_family" => {
                item.profile.flavor_family = value.to_lowercase()
            }
            "texture" => item.profile.texture = value.to_lowercase(),
            "temp" | "temperature" => item.profile.temperature = value.to_lowercase(),
            "sweet" => item.profile.sweet = parse_u8(value, item.profile.sweet),
            "salty" | "salt" => item.profile.salty = parse_u8(value, item.profile.salty),
            "sour" | "acid" | "acidic" => item.profile.sour = parse_u8(value, item.profile.sour),
            "bitter" => item.profile.bitter = parse_u8(value, item.profile.bitter),
            "umami" => item.profile.umami = parse_u8(value, item.profile.umami),
            "aroma" => item.profile.aroma = parse_u8(value, item.profile.aroma),
            "color" | "colour" | "color_salience" => {
                item.profile.color_salience = parse_u8(value, item.profile.color_salience)
            }
            "novelty" | "novel" => item.profile.novelty = parse_u8(value, item.profile.novelty),
            _ => {}
        }
    }
    item.visibility = clamp10(item.visibility);
    item.access_friction = clamp10(item.access_friction);
    item.profile.sweet = clamp10(item.profile.sweet);
    item.profile.salty = clamp10(item.profile.salty);
    item.profile.sour = clamp10(item.profile.sour);
    item.profile.bitter = clamp10(item.profile.bitter);
    item.profile.umami = clamp10(item.profile.umami);
    item.profile.aroma = clamp10(item.profile.aroma);
    item.profile.color_salience = clamp10(item.profile.color_salience);
    item.profile.novelty = clamp10(item.profile.novelty);
    item
}

fn parse_u8(value: &str, default: u8) -> u8 {
    value.parse::<u8>().map(clamp10).unwrap_or(default)
}

fn sample_context() -> FoodContext {
    FoodContext {
        title: "after-school snack shelf".into(),
        context_type: ContextType::SnackShelf,
        participant_count: 2,
        safety_flags: vec![],
        past_boredom: None,
        past_satisfaction: None,
        items: vec![
            parse_item("label=crackers,role=anchor,flavor=savory,texture=crunchy,temp=room,salty=7,umami=3,aroma=4,color=5,novelty=5,visibility=8,friction=2"),
            parse_item("label=grapes,role=contrast,flavor=sweet,texture=juicy,temp=cold,sweet=8,aroma=5,color=7,novelty=6,visibility=8,friction=2"),
            parse_item("label=spicy chips,role=novelty,flavor=savory,texture=crunchy,temp=room,salty=8,aroma=7,color=8,novelty=9,visibility=9,friction=1"),
            parse_item("label=gummy candy,role=novelty,flavor=sweet,texture=chewy,temp=room,sweet=9,aroma=6,color=9,novelty=9,visibility=9,friction=1"),
        ],
    }
}
