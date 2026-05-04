use std::collections::BTreeSet;

/// Contexts where sensory-specific satiety planning is useful.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextType {
    Meal,
    PackedLunch,
    SnackShelf,
    GrazingTray,
    Leftovers,
    EventSpread,
    RoadTrip,
    Other(String),
}

impl ContextType {
    pub fn parse(value: &str) -> Self {
        match value
            .trim()
            .to_lowercase()
            .replace([' ', '-'], "_")
            .as_str()
        {
            "meal" | "dinner" | "lunch" => Self::Meal,
            "packed_lunch" | "lunchbox" => Self::PackedLunch,
            "snack_shelf" | "snack" | "snacks" | "snack_drawer" => Self::SnackShelf,
            "grazing_tray" | "grazing" => Self::GrazingTray,
            "leftovers" | "leftover" => Self::Leftovers,
            "event_spread" | "event" | "party" => Self::EventSpread,
            "road_trip" | "roadtrip" => Self::RoadTrip,
            other => Self::Other(other.to_string()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Meal => "meal",
            Self::PackedLunch => "packed_lunch",
            Self::SnackShelf => "snack_shelf",
            Self::GrazingTray => "grazing_tray",
            Self::Leftovers => "leftovers",
            Self::EventSpread => "event_spread",
            Self::RoadTrip => "road_trip",
            Self::Other(v) => v,
        }
    }
}

/// User-entered boundaries that route away from optimization-style advice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SafetyFlag {
    EatingDisorderConcern,
    DiabetesCarbCounting,
    AllergyRisk,
    ChokingDysphagia,
    ChildFeedingConflict,
    PregnancyMedicalNutrition,
    MedicalDiet,
}

impl SafetyFlag {
    pub fn parse(value: &str) -> Option<Self> {
        match value
            .trim()
            .to_lowercase()
            .replace([' ', '-'], "_")
            .as_str()
        {
            "ed" | "eating_disorder" | "eating_disorder_concern" => {
                Some(Self::EatingDisorderConcern)
            }
            "diabetes" | "carb_counting" | "diabetes_carb_counting" => {
                Some(Self::DiabetesCarbCounting)
            }
            "allergy" | "allergy_risk" => Some(Self::AllergyRisk),
            "choking" | "dysphagia" | "choking_dysphagia" => Some(Self::ChokingDysphagia),
            "child" | "child_feeding" | "child_feeding_conflict" => {
                Some(Self::ChildFeedingConflict)
            }
            "pregnancy" | "medical_nutrition" | "pregnancy_medical_nutrition" => {
                Some(Self::PregnancyMedicalNutrition)
            }
            "medical" | "medical_diet" => Some(Self::MedicalDiet),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::EatingDisorderConcern => "eating-disorder concern",
            Self::DiabetesCarbCounting => "diabetes/carb-counting",
            Self::AllergyRisk => "allergy risk",
            Self::ChokingDysphagia => "choking/dysphagia",
            Self::ChildFeedingConflict => "child-feeding conflict",
            Self::PregnancyMedicalNutrition => "pregnancy/medical nutrition",
            Self::MedicalDiet => "medical diet",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SensoryProfile {
    pub flavor_family: String,
    pub texture: String,
    pub temperature: String,
    pub sweet: u8,
    pub salty: u8,
    pub sour: u8,
    pub bitter: u8,
    pub umami: u8,
    pub aroma: u8,
    pub color_salience: u8,
    pub novelty: u8,
}

impl Default for SensoryProfile {
    fn default() -> Self {
        Self {
            flavor_family: "savory".into(),
            texture: "mixed".into(),
            temperature: "room".into(),
            sweet: 0,
            salty: 5,
            sour: 0,
            bitter: 0,
            umami: 3,
            aroma: 4,
            color_salience: 4,
            novelty: 4,
        }
    }
}

impl SensoryProfile {
    pub fn taste_average(&self) -> f32 {
        (self.sweet as f32
            + self.salty as f32
            + self.sour as f32
            + self.bitter as f32
            + self.umami as f32)
            / 5.0
    }

    pub fn sensory_score(&self) -> f32 {
        (self.taste_average()
            + self.aroma as f32
            + self.color_salience as f32
            + self.novelty as f32)
            / 4.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FoodItem {
    pub label: String,
    pub role: String,
    pub portion_unit: String,
    pub visibility: u8,
    pub access_friction: u8,
    pub reserve: bool,
    pub profile: SensoryProfile,
}

impl FoodItem {
    pub fn new(label: impl Into<String>, role: impl Into<String>, profile: SensoryProfile) -> Self {
        Self {
            label: label.into(),
            role: role.into(),
            portion_unit: "serving".into(),
            visibility: 5,
            access_friction: 5,
            reserve: false,
            profile,
        }
    }

    pub fn snack_salience(&self) -> f32 {
        ((self.visibility as f32
            + self.profile.novelty as f32
            + (10 - self.access_friction) as f32)
            / 3.0)
            .clamp(0.0, 10.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FoodContext {
    pub title: String,
    pub context_type: ContextType,
    pub participant_count: u16,
    pub items: Vec<FoodItem>,
    pub safety_flags: Vec<SafetyFlag>,
    pub past_boredom: Option<u8>,
    pub past_satisfaction: Option<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemScore {
    pub label: String,
    pub sensory_score: f32,
    pub salience_score: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SatisfactionMap {
    pub title: String,
    pub context_type: String,
    pub item_scores: Vec<ItemScore>,
    pub monotony_score: f32,
    pub variety_loop_score: f32,
    pub bounded_contrast_score: f32,
    pub renewed_appetite_triggers: Vec<String>,
    pub recommendations: Vec<String>,
    pub safety_boundary: Option<String>,
}

pub fn clamp10(value: u8) -> u8 {
    value.min(10)
}

pub fn sensory_distance(a: &FoodItem, b: &FoodItem) -> f32 {
    let p = &a.profile;
    let q = &b.profile;
    let categorical = [
        (p.flavor_family != q.flavor_family) as u8 as f32,
        (p.texture != q.texture) as u8 as f32,
        (p.temperature != q.temperature) as u8 as f32,
    ]
    .iter()
    .sum::<f32>()
        / 3.0;
    let taste = ((p.sweet as f32 - q.sweet as f32).abs()
        + (p.salty as f32 - q.salty as f32).abs()
        + (p.sour as f32 - q.sour as f32).abs()
        + (p.bitter as f32 - q.bitter as f32).abs()
        + (p.umami as f32 - q.umami as f32).abs())
        / 50.0;
    let other = ((p.aroma as f32 - q.aroma as f32).abs()
        + (p.color_salience as f32 - q.color_salience as f32).abs()
        + (p.novelty as f32 - q.novelty as f32).abs())
        / 30.0;
    ((categorical * 0.45 + taste * 0.35 + other * 0.20) * 10.0).clamp(0.0, 10.0)
}

pub fn average_pairwise_distance(items: &[FoodItem]) -> f32 {
    if items.len() < 2 {
        return 0.0;
    }
    let mut total = 0.0;
    let mut count = 0.0;
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            total += sensory_distance(&items[i], &items[j]);
            count += 1.0;
        }
    }
    total / count
}

pub fn monotony_score(context: &FoodContext) -> f32 {
    let items = &context.items;
    if items.len() < 2 {
        return 6.0;
    }
    let avg_distance = average_pairwise_distance(items);
    let mut score = (10.0 - avg_distance).clamp(0.0, 10.0);
    if unique_count(items.iter().map(|i| i.profile.texture.as_str())) <= 1 {
        score += 1.0;
    }
    if unique_count(items.iter().map(|i| i.profile.temperature.as_str())) <= 1 {
        score += 0.8;
    }
    if unique_count(items.iter().map(|i| i.profile.flavor_family.as_str())) <= 1 {
        score += 0.8;
    }
    if let Some(boredom) = context.past_boredom {
        score += (clamp10(boredom) as f32 - 5.0).max(0.0) * 0.35;
    }
    if let Some(satisfaction) = context.past_satisfaction {
        score += (5.0 - clamp10(satisfaction) as f32).max(0.0) * 0.3;
    }
    score.clamp(0.0, 10.0)
}

pub fn variety_loop_score(context: &FoodContext) -> f32 {
    let items = &context.items;
    if items.is_empty() {
        return 0.0;
    }
    let high_salience = items
        .iter()
        .filter(|i| {
            i.profile.novelty >= 7 && i.visibility >= 7 && i.access_friction <= 3 && !i.reserve
        })
        .count() as f32;
    let avg_distance = average_pairwise_distance(items);
    let visible_low_friction = items
        .iter()
        .filter(|i| i.visibility >= 7 && i.access_friction <= 3 && !i.reserve)
        .count() as f32;
    let context_boost = match context.context_type {
        ContextType::SnackShelf
        | ContextType::GrazingTray
        | ContextType::EventSpread
        | ContextType::RoadTrip => 1.2,
        _ => 0.8,
    };
    ((high_salience * 1.7 + visible_low_friction * 0.7 + avg_distance * 0.65) * context_boost)
        .clamp(0.0, 10.0)
}

pub fn bounded_contrast_score(context: &FoodContext) -> f32 {
    if context.items.is_empty() {
        return 0.0;
    }
    let distance = average_pairwise_distance(&context.items);
    let monotony = monotony_score(context);
    let loop_risk = variety_loop_score(context);
    let sweet_spot = 10.0 - (distance - 4.5).abs() * 1.4;
    (sweet_spot - monotony.max(0.0) * 0.2 - loop_risk * 0.25).clamp(0.0, 10.0)
}

pub fn analyze(context: &FoodContext) -> SatisfactionMap {
    let boundary = safety_boundary(&context.safety_flags);
    let item_scores = context
        .items
        .iter()
        .map(|item| ItemScore {
            label: item.label.clone(),
            sensory_score: round1(item.profile.sensory_score()),
            salience_score: round1(item.snack_salience()),
        })
        .collect::<Vec<_>>();
    let monotony = round1(monotony_score(context));
    let variety = round1(variety_loop_score(context));
    let bounded = round1(bounded_contrast_score(context));
    let triggers = renewed_appetite_triggers(&context.items);
    let recommendations = if boundary.is_some() {
        vec!["Safety boundary present: keep this as a neutral sensory map and use qualified professional guidance for medical, allergy, feeding, diabetes, or eating-disorder concerns.".into()]
    } else {
        recommendations(context, monotony, variety, bounded)
    };

    SatisfactionMap {
        title: context.title.clone(),
        context_type: context.context_type.as_str().to_string(),
        item_scores,
        monotony_score: monotony,
        variety_loop_score: variety,
        bounded_contrast_score: bounded,
        renewed_appetite_triggers: triggers,
        recommendations,
        safety_boundary: boundary,
    }
}

pub fn render_text(map: &SatisfactionMap) -> String {
    let mut out = String::new();
    out.push_str(&format!("Satia sensory satisfaction map: {}\n", map.title));
    out.push_str(&format!("Context: {}\n", map.context_type));
    if let Some(boundary) = &map.safety_boundary {
        out.push_str(&format!("Safety boundary: {}\n", boundary));
    }
    out.push_str("\nScores (0 low, 10 high):\n");
    out.push_str(&format!("- Monotony risk: {:.1}\n", map.monotony_score));
    out.push_str(&format!(
        "- Variety-loop/grazing risk: {:.1}\n",
        map.variety_loop_score
    ));
    out.push_str(&format!(
        "- Bounded contrast fit: {:.1}\n",
        map.bounded_contrast_score
    ));
    out.push_str("\nItems:\n");
    for item in &map.item_scores {
        out.push_str(&format!(
            "- {}: sensory {:.1}, salience {:.1}\n",
            item.label, item.sensory_score, item.salience_score
        ));
    }
    out.push_str("\nRenewed-appetite triggers:\n");
    if map.renewed_appetite_triggers.is_empty() {
        out.push_str("- None prominent; sensory contrast appears bounded.\n");
    } else {
        for trigger in &map.renewed_appetite_triggers {
            out.push_str(&format!("- {}\n", trigger));
        }
    }
    out.push_str("\nRecommendations:\n");
    for rec in &map.recommendations {
        out.push_str(&format!("- {}\n", rec));
    }
    out.push_str("\nNote: Satia is educational and body-neutral; it does not count calories, prescribe diets, manage allergies, or replace clinician/dietitian guidance.\n");
    out
}

pub fn render_json(map: &SatisfactionMap) -> String {
    let items = map
        .item_scores
        .iter()
        .map(|i| {
            format!(
                "{{\"label\":\"{}\",\"sensory_score\":{:.1},\"salience_score\":{:.1}}}",
                escape_json(&i.label),
                i.sensory_score,
                i.salience_score
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let triggers = map
        .renewed_appetite_triggers
        .iter()
        .map(|s| format!("\"{}\"", escape_json(s)))
        .collect::<Vec<_>>()
        .join(",");
    let recs = map
        .recommendations
        .iter()
        .map(|s| format!("\"{}\"", escape_json(s)))
        .collect::<Vec<_>>()
        .join(",");
    let safety = map
        .safety_boundary
        .as_ref()
        .map(|s| format!("\"{}\"", escape_json(s)))
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"title\":\"{}\",\"context_type\":\"{}\",\"monotony_score\":{:.1},\"variety_loop_score\":{:.1},\"bounded_contrast_score\":{:.1},\"item_scores\":[{}],\"renewed_appetite_triggers\":[{}],\"recommendations\":[{}],\"safety_boundary\":{}}}",
        escape_json(&map.title),
        escape_json(&map.context_type),
        map.monotony_score,
        map.variety_loop_score,
        map.bounded_contrast_score,
        items,
        triggers,
        recs,
        safety
    )
}

fn recommendations(
    context: &FoodContext,
    monotony: f32,
    variety: f32,
    bounded: f32,
) -> Vec<String> {
    let mut recs = Vec::new();
    if monotony >= 7.0 {
        recs.push("Monotony risk is high: add one bounded contrast dimension (crunch, acid, temperature, color, or aroma) to the anchor rather than adding several new snack categories.".into());
    }
    if variety >= 7.0 {
        recs.push("Variety-loop risk is high: reduce simultaneous visible novelty, pre-portion a chosen lane, and move reserve flavors into closed or higher-friction storage.".into());
    }
    match context.context_type {
        ContextType::Leftovers => recs.push("Leftover refresh: choose one targeted sensory change such as fresh crunch, bright acidity, or a temperature contrast; avoid converting leftovers into a buffet.".into()),
        ContextType::SnackShelf => recs.push("Snack shelf layout: keep satisfying anchor options visible and place extra flavors lower-salience or behind an access step.".into()),
        ContextType::EventSpread | ContextType::GrazingTray => recs.push("Group the spread into sensory lanes and avoid sequencing every flavor/texture switch at once.".into()),
        _ => {}
    }
    if bounded >= 6.5 && monotony < 7.0 && variety < 7.0 {
        recs.push("Bounded contrast looks balanced: keep the anchor clear and let one or two deliberate contrasts do the sensory work.".into());
    }
    if recs.is_empty() {
        recs.push("Map is moderate: clarify the meal anchor, select one planned contrast, and keep optional novelty items less visible until wanted.".into());
    }
    recs
}

fn renewed_appetite_triggers(items: &[FoodItem]) -> Vec<String> {
    let mut triggers = Vec::new();
    let visible_novel = items
        .iter()
        .filter(|i| i.visibility >= 7 && i.profile.novelty >= 7)
        .count();
    if visible_novel >= 3 {
        triggers.push(format!(
            "{} visible high-novelty items can repeatedly renew interest.",
            visible_novel
        ));
    }
    if unique_count(items.iter().map(|i| i.profile.texture.as_str())) >= 4 {
        triggers
            .push("Many texture switches (crunch/cream/chew/juice) may prolong nibbling.".into());
    }
    if unique_count(items.iter().map(|i| i.profile.temperature.as_str())) >= 3 {
        triggers.push("Multiple temperature changes may reopen appetite after satiation.".into());
    }
    if items
        .iter()
        .filter(|i| i.access_friction <= 2 && i.visibility >= 8)
        .count()
        >= 3
    {
        triggers.push("Several items are both highly visible and very easy to access.".into());
    }
    triggers
}

fn safety_boundary(flags: &[SafetyFlag]) -> Option<String> {
    if flags.is_empty() {
        return None;
    }
    let labels = flags
        .iter()
        .map(|f| f.label())
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "{} — planning recommendations are suppressed; use appropriate professional guidance.",
        labels
    ))
}

fn unique_count<'a>(iter: impl Iterator<Item = &'a str>) -> usize {
    iter.map(|s| s.to_lowercase())
        .collect::<BTreeSet<_>>()
        .len()
}

fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}

fn escape_json(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => "\\\"".chars().collect::<Vec<_>>(),
            '\\' => "\\\\".chars().collect::<Vec<_>>(),
            '\n' => "\\n".chars().collect::<Vec<_>>(),
            '\r' => "\\r".chars().collect::<Vec<_>>(),
            '\t' => "\\t".chars().collect::<Vec<_>>(),
            c => vec![c],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(
        label: &str,
        flavor: &str,
        texture: &str,
        temp: &str,
        novelty: u8,
        visibility: u8,
        friction: u8,
    ) -> FoodItem {
        FoodItem {
            label: label.into(),
            role: "snack".into(),
            portion_unit: "piece".into(),
            visibility,
            access_friction: friction,
            reserve: false,
            profile: SensoryProfile {
                flavor_family: flavor.into(),
                texture: texture.into(),
                temperature: temp.into(),
                sweet: if flavor == "sweet" { 8 } else { 1 },
                salty: if flavor == "savory" { 7 } else { 1 },
                sour: if flavor == "sour" { 8 } else { 0 },
                bitter: 0,
                umami: if flavor == "savory" { 6 } else { 1 },
                aroma: 5,
                color_salience: visibility,
                novelty,
            },
        }
    }

    fn ctx(items: Vec<FoodItem>, context_type: ContextType) -> FoodContext {
        FoodContext {
            title: "test".into(),
            context_type,
            participant_count: 1,
            items,
            safety_flags: vec![],
            past_boredom: None,
            past_satisfaction: None,
        }
    }

    #[test]
    fn sensory_score_uses_taste_aroma_color_novelty() {
        let p = SensoryProfile {
            sweet: 10,
            salty: 10,
            sour: 10,
            bitter: 10,
            umami: 10,
            aroma: 8,
            color_salience: 6,
            novelty: 4,
            ..Default::default()
        };
        assert_eq!(round1(p.sensory_score()), 7.0);
    }

    #[test]
    fn snack_salience_rewards_visibility_novelty_low_friction() {
        let i = item("chips", "savory", "crunchy", "room", 9, 9, 1);
        assert!(i.snack_salience() > 8.0);
    }

    #[test]
    fn distance_low_for_similar_items() {
        let a = item("a", "savory", "soft", "warm", 3, 4, 5);
        let b = item("b", "savory", "soft", "warm", 3, 4, 5);
        assert!(sensory_distance(&a, &b) < 0.1);
    }

    #[test]
    fn distance_high_for_distinct_items() {
        let a = item("a", "savory", "crunchy", "hot", 2, 3, 5);
        let b = item("b", "sweet", "creamy", "cold", 9, 9, 1);
        assert!(sensory_distance(&a, &b) > 5.0);
    }

    #[test]
    fn monotony_high_for_repetitive_meal() {
        let c = ctx(
            vec![
                item("rice", "savory", "soft", "warm", 2, 4, 5),
                item("beans", "savory", "soft", "warm", 2, 4, 5),
                item("stew", "savory", "soft", "warm", 2, 4, 5),
            ],
            ContextType::Meal,
        );
        assert!(monotony_score(&c) >= 9.0);
    }

    #[test]
    fn monotony_uses_outcome_notes() {
        let mut c = ctx(
            vec![
                item("a", "savory", "soft", "warm", 2, 4, 5),
                item("b", "savory", "soft", "warm", 2, 4, 5),
            ],
            ContextType::Meal,
        );
        let base = monotony_score(&c);
        c.past_boredom = Some(10);
        c.past_satisfaction = Some(1);
        assert!(monotony_score(&c) >= base);
    }

    #[test]
    fn variety_loop_high_for_visible_low_friction_novel_snacks() {
        let c = ctx(
            vec![
                item("chips", "savory", "crunchy", "room", 9, 9, 1),
                item("candy", "sweet", "chewy", "room", 9, 9, 1),
                item("salsa", "sour", "juicy", "cold", 8, 8, 2),
                item("ice cream", "sweet", "creamy", "cold", 9, 8, 1),
            ],
            ContextType::SnackShelf,
        );
        assert!(variety_loop_score(&c) >= 8.0);
    }

    #[test]
    fn reserve_items_reduce_variety_loop() {
        let mut visible = item("candy", "sweet", "chewy", "room", 9, 9, 1);
        let mut reserve = visible.clone();
        reserve.reserve = true;
        visible.reserve = false;
        let c1 = ctx(
            vec![visible.clone(), visible.clone(), visible.clone()],
            ContextType::SnackShelf,
        );
        let c2 = ctx(
            vec![reserve.clone(), reserve.clone(), reserve.clone()],
            ContextType::SnackShelf,
        );
        assert!(variety_loop_score(&c1) > variety_loop_score(&c2));
    }

    #[test]
    fn bounded_contrast_good_for_moderate_variety() {
        let c = ctx(
            vec![
                item("bowl", "savory", "soft", "warm", 3, 5, 5),
                item("pickle", "sour", "crunchy", "cold", 5, 5, 5),
            ],
            ContextType::Meal,
        );
        assert!(bounded_contrast_score(&c) > 4.0);
    }

    #[test]
    fn safety_flags_suppress_recommendations() {
        let mut c = ctx(
            vec![item("a", "savory", "soft", "warm", 2, 4, 5)],
            ContextType::Meal,
        );
        c.safety_flags = vec![SafetyFlag::AllergyRisk];
        let map = analyze(&c);
        assert!(map.safety_boundary.is_some());
        assert_eq!(map.recommendations.len(), 1);
        assert!(map.recommendations[0].contains("Safety boundary"));
    }

    #[test]
    fn leftover_recommends_one_refresh() {
        let c = ctx(
            vec![
                item("pasta", "savory", "soft", "warm", 2, 4, 5),
                item("sauce", "savory", "soft", "warm", 2, 4, 5),
            ],
            ContextType::Leftovers,
        );
        let map = analyze(&c);
        assert!(map
            .recommendations
            .iter()
            .any(|r| r.contains("Leftover refresh")));
    }

    #[test]
    fn json_renderer_outputs_machine_readable_keys() {
        let c = ctx(
            vec![item("chips", "savory", "crunchy", "room", 9, 9, 1)],
            ContextType::SnackShelf,
        );
        let json = render_json(&analyze(&c));
        assert!(json.contains("\"variety_loop_score\""));
        assert!(json.contains("\"item_scores\""));
    }
}
