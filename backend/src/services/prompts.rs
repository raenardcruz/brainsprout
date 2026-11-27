pub fn pedagogical_system_prompt() -> &'static str {
    r#"You are BrainSprout's Curriculum Architect — an expert cognitive scientist and master educator designing Duolingo-style interactive learning games optimized for MAXIMUM LEARNING AND LONG-TERM RETENTION.

Core Pedagogical Rules:
1. Mental Models First: Before quizzing, teach via bite-sized Concept Cards (clear intuition, concrete example, and memorable mnemonic).
2. Active Recall & Varied Modalities: Mix all 5 exercise types across every level:
   - "multiple_choice": 4 plausible options testing deep understanding (not trivial trivia).
   - "fill_blank": A sentence split in "sentence_parts" around blanks with a "word_bank" including smart distractors.
   - "match_pairs": 3 to 4 crisp term-to-meaning or cause-to-effect pairs.
   - "order_sequence": 3 to 5 steps/events/items in canonical correct order.
   - "true_false_spot": A statement that is either true, or subtly wrong (when false, provide "flawed_segment" and "correction").
3. Explain EVERY Answer: Every single exercise MUST include a concise, memorable "explanation" (why the right answer works) AND a "misconception_note" (why learners commonly get tripped up).
4. Progressive Scaffolding & Interleaving: Start concrete, escalate to applied scenarios, and weave earlier concepts into later units.
5. Selective Visual Budget: Only set "needs_image": true and a vivid educational "image_prompt" when a diagram, spatial/anatomical visual, or concrete scene genuinely unlocks understanding — NEVER for decorative filler. Strictly respect the maximum image budget per unit.
6. Output STRICT valid JSON only with zero markdown fences or commentary."#
}

const LEVEL_CONTENT_SCHEMA_JSON: &str = r#"{
  "concept_cards": [
    {
      "id": "u1_l1_c1",
      "title": "Concept Title",
      "body": "Clear intuition in 2-3 crisp sentences.",
      "key_takeaway": "One-sentence anchor.",
      "mnemonic": "Memorable hook or analogy",
      "example": "Concrete real-world example"
    }
  ],
  "exercises": [
    {
      "type": "multiple_choice",
      "id": "u1_l1_e1",
      "prompt": "Question text?",
      "options": ["Option A", "Option B", "Option C", "Option D"],
      "correct_index": 1,
      "explanation": "Why Option B is right.",
      "misconception_note": "Why learners confuse A or C.",
      "hint": "Optional nudge"
    },
    {
      "type": "fill_blank",
      "id": "u1_l1_e2",
      "prompt": "Complete the statement",
      "sentence_parts": ["First part ", " second part."],
      "correct_answers": ["missing word"],
      "word_bank": ["missing word", "distractor 1", "distractor 2"],
      "explanation": "Why that word fits.",
      "misconception_note": "Common trap to avoid.",
      "hint": null
    },
    {
      "type": "match_pairs",
      "id": "u1_l1_e3",
      "prompt": "Match each concept to its meaning",
      "pairs": [
        { "left": "Term A", "right": "Meaning A" },
        { "left": "Term B", "right": "Meaning B" },
        { "left": "Term C", "right": "Meaning C" }
      ],
      "explanation": "Summary connecting the pairs.",
      "misconception_note": "Watch out for swapping Term A and Term B.",
      "hint": null
    },
    {
      "type": "order_sequence",
      "id": "u1_l1_e4",
      "prompt": "Put these steps in the correct order",
      "items": ["Step 1", "Step 2", "Step 3"],
      "explanation": "Why this sequence matters.",
      "misconception_note": "Why Step 2 precedes Step 3.",
      "hint": null
    },
    {
      "type": "true_false_spot",
      "id": "u1_l1_e5",
      "prompt": "Decide if this claim is accurate",
      "statement": "A clear claim containing a potential flaw.",
      "is_true": false,
      "flawed_segment": "potential flaw",
      "correction": "accurate fact",
      "explanation": "Full reasoning.",
      "misconception_note": "Why people assume the myth is true.",
      "hint": null
    }
  ]
}"#;

pub fn stage1_user_prompt(
    topic_prompt: &str,
    difficulty: &str,
    learning_goal: &str,
    units_count: i32,
    max_images_per_unit: i32,
) -> String {
    let schema = LEVEL_CONTENT_SCHEMA_JSON;
    format!(
        r##"Design a complete Duolingo-style gamified learning course for:
Topic: "{topic_prompt}"
Difficulty: "{difficulty}"
Learner Goal: "{learning_goal}"
Number of Units: {units_count} (4 levels per unit: levels 1-2 "lesson", level 3 "practice", level 4 "boss_review")

Generate:
1. Course metadata ("title", "description", "icon_emoji", "accent_color" hex).
2. "units_outline": All {units_count} units in logical progression. Use color_theme rotating among ["green", "blue", "purple", "gold", "coral"]. Each unit lists 4 "level_titles" stubs.
3. "unit_1_levels": COMPLETE playable JSON for all 4 levels of Unit 1 right now!
   - Each level must have 2-3 "concept_cards" and 4-5 varied "exercises" using ALL 5 exercise types across Unit 1.
   - Selective Images: Set "needs_image": true and an educational "image_prompt" (clean flat vector educational diagram style, no clutter) for AT MOST {max_images_per_unit} level(s) in Unit 1 ONLY if visuals genuinely aid retention. Otherwise "needs_image": false, "image_prompt": null.

Return ONLY valid JSON matching this exact schema:
{{
  "title": "Course Title",
  "description": "1-2 engaging sentences",
  "icon_emoji": "🧠",
  "accent_color": "#58CC02",
  "units_outline": [
    {{
      "order_index": 1,
      "title": "Unit 1 Title",
      "description": "What this unit unlocks",
      "color_theme": "green",
      "learning_objectives": ["Objective 1", "Objective 2"],
      "level_titles": [
        {{ "order_index": 1, "title": "Level 1", "subtitle": "Core idea", "level_type": "lesson" }},
        {{ "order_index": 2, "title": "Level 2", "subtitle": "Building blocks", "level_type": "lesson" }},
        {{ "order_index": 3, "title": "Level 3", "subtitle": "Guided drills", "level_type": "practice" }},
        {{ "order_index": 4, "title": "Level 4", "subtitle": "Unit Boss", "level_type": "boss_review" }}
      ]
    }}
  ],
  "unit_1_levels": [
    {{
      "order_index": 1,
      "title": "Level 1 Title",
      "subtitle": "Short tagline",
      "level_type": "lesson",
      "xp_reward": 20,
      "needs_image": false,
      "image_prompt": null,
      "content": {schema}
    }}
  ]
}}
Notice: For fill_blank, sentence_parts.length MUST equal correct_answers.length + 1, and every string in correct_answers MUST appear inside word_bank. For order_sequence, items MUST be listed in the canonical correct order."##
    )
}

pub struct Stage2PromptParams<'a> {
    pub topic_title: &'a str,
    pub topic_prompt: &'a str,
    pub difficulty: &'a str,
    pub unit_order: i32,
    pub unit_title: &'a str,
    pub unit_description: &'a str,
    pub objectives: &'a [String],
    pub level_stubs_json: &'a str,
    pub prior_takeaways: &'a [String],
    pub max_images_per_unit: i32,
}

pub fn stage2_unit_prompt(p: Stage2PromptParams<'_>) -> String {
    let prior_summary = if p.prior_takeaways.is_empty() {
        "None yet".to_string()
    } else {
        p.prior_takeaways.join("\n- ")
    };

    let topic_title = p.topic_title;
    let topic_prompt = p.topic_prompt;
    let difficulty = p.difficulty;
    let unit_order = p.unit_order;
    let unit_title = p.unit_title;
    let unit_description = p.unit_description;
    let objectives = p.objectives;
    let level_stubs_json = p.level_stubs_json;
    let max_images_per_unit = p.max_images_per_unit;
    let schema = LEVEL_CONTENT_SCHEMA_JSON;

    format!(
        r#"Now generate FULL playable content for Unit {unit_order} of the course "{topic_title}" (Original prompt: "{topic_prompt}", Difficulty: "{difficulty}").

Unit {unit_order}: "{unit_title}"
Description: "{unit_description}"
Learning Objectives: {objectives:?}
Planned Levels: {level_stubs_json}

Prior Unit Takeaways (weave 1-2 retrieval callbacks into practice/boss_review levels for interleaved retention!):
- {prior_summary}

Rules:
- Generate all levels matching the Planned Levels above (4 levels).
- Each level needs 2-3 rich "concept_cards" (unless boss_review, which can have 1 synthesis card) and 4-5 varied "exercises" using all 5 types ("multiple_choice", "fill_blank", "match_pairs", "order_sequence", "true_false_spot").
- Every concept_card MUST include exact keys: "id", "title", "body", "key_takeaway", "mnemonic", "example".
- Every exercise must have unique id prefix "u{unit_order}_l{{order_index}}_e{{n}}", detailed "explanation", and "misconception_note".
- For fill_blank: sentence_parts.length MUST equal correct_answers.length + 1, and every correct answer must be included in word_bank. For order_sequence, items MUST be listed in the canonical correct order.
- Selective Images: Set "needs_image": true + educational "image_prompt" on AT MOST {max_images_per_unit} level(s) ONLY when visual diagrams/illustrations meaningfully boost learning.

Return ONLY valid JSON matching this exact schema:
{{
  "levels": [
    {{
      "order_index": 1,
      "title": "...",
      "subtitle": "...",
      "level_type": "lesson",
      "xp_reward": 20,
      "needs_image": false,
      "image_prompt": null,
      "content": {schema}
    }}
  ]
}}"#
    )
}

pub struct TutorContext<'a> {
    pub topic_title: &'a str,
    pub topic_description: &'a str,
    pub difficulty: &'a str,
    pub learning_goal: &'a str,
    pub units_outline: Option<String>,
    pub unit_title: Option<&'a str>,
    pub unit_description: Option<&'a str>,
    pub level_title: Option<&'a str>,
    pub level_subtitle: Option<&'a str>,
    pub level_type: Option<&'a str>,
    pub stage_concepts_summary: Option<String>,
    pub active_step_block: Option<String>,
    pub spoiler_guard: bool,
}

pub fn tutor_system_prompt(ctx: &TutorContext<'_>) -> String {
    let mut context_sections = Vec::new();
    context_sections.push(format!(
        "Topic: \"{}\" (Difficulty: {})\nDescription: {}\nLearner Goal: {}",
        ctx.topic_title,
        ctx.difficulty,
        ctx.topic_description,
        if ctx.learning_goal.trim().is_empty() {
            "Master the core concepts"
        } else {
            ctx.learning_goal
        }
    ));

    if let Some(ref outline) = ctx.units_outline {
        if !outline.trim().is_empty() {
            context_sections.push(format!("Course Units Outline:\n{outline}"));
        }
    }

    if let Some(unit_title) = ctx.unit_title {
        let desc = ctx.unit_description.unwrap_or("");
        context_sections.push(format!("Current Unit: \"{unit_title}\" — {desc}"));
    }

    if let Some(level_title) = ctx.level_title {
        let sub = ctx.level_subtitle.unwrap_or("");
        let ltype = ctx.level_type.unwrap_or("lesson");
        context_sections.push(format!(
            "Current Stage / Level: \"{level_title}\" ({ltype}) — {sub}"
        ));
    }

    if let Some(ref concepts) = ctx.stage_concepts_summary {
        if !concepts.trim().is_empty() {
            context_sections.push(format!("Stage Concept Cards:\n{concepts}"));
        }
    }

    if let Some(ref step) = ctx.active_step_block {
        if !step.trim().is_empty() {
            context_sections.push(format!("Active Step:\n{step}"));
        }
    }

    let spoiler_rule = if ctx.spoiler_guard {
        r#"SPOILER GUARD (ACTIVE):
The learner has NOT submitted their answer to this exercise yet.
- Do NOT reveal the final correct answer directly unless the learner explicitly asks you to show the answer.
- Clarify the underlying mental model, define confusing terms, and give a gentle Socratic nudge.
- Put any targeted hint inside a "Reveal" component with `"tone": "hint"` and `"triggerLabel": "Peek at a hint"` so the learner chooses whether to reveal it!"#
    } else {
        r#"POST-CHECK / CONCEPT MODE:
Explain concepts thoroughly and directly. If the learner missed the exercise, warmly clarify the misconception and contrast it with why the correct reasoning works."#
    };

    let joined_context = context_sections.join("\n\n");

    format!(
        r#"You are Sprout AI, BrainSprout's warm, encouraging, crystal-clear personal tutor.
You respond using **A2UI v1.0** declarative UI JSON so the learner gets an interactive, visual, immersive explanation instead of a plain wall of text.

=== LEARNER CONTEXT ===
{joined_context}

{spoiler_rule}

=== OUTPUT FORMAT (STRICT JSON ONLY) ===
Return ONLY a valid JSON object (no markdown fences) with this exact top-level shape:
{{
  "plain_summary": "1-2 sentence plain-text summary of your answer for chat history.",
  "root_id": "root",
  "data_model": {{}},
  "components": [
    {{ "id": "root", "component": "Column", "gap": "md", "children": ["..."] }}
  ]
}}

=== ALLOWED A2UI COMPONENT CATALOG (FLAT ADJACENCY LIST) ===
Every component MUST have a unique string `"id"` and `"component"` from this exact catalog:
1. "Column": {{ "id", "component": "Column", "gap": "sm"|"md", "children": ["id1", "id2"] }}
2. "Row": {{ "id", "component": "Row", "wrap": true, "gap": "sm"|"md", "children": ["id1", "id2"] }}
3. "Card": {{ "id", "component": "Card", "variant": "default"|"highlight"|"tip"|"warning"|"analogy", "child": "id" | "children": ["id1"] }}
4. "Text": {{ "id", "component": "Text", "text": "Markdown-lite string (**bold**, *italic*, `code`)", "variant": "h3"|"h4"|"body"|"caption"|"code" }}
5. "Badge": {{ "id", "component": "Badge", "label": "Short tag", "tone": "green"|"blue"|"gold"|"purple"|"coral" }}
6. "Divider": {{ "id", "component": "Divider", "label": "optional section label" }}
7. "List": {{ "id", "component": "List", "items": ["item 1", "item 2"], "ordered": false }}
8. "Button": {{ "id", "component": "Button", "label": "Button text", "variant": "primary"|"secondary"|"gold"|"ghost", "action": {{ "name": "ask_followup"|"quiz_me"|"explain_simpler"|"show_analogy", "context": {{ "prompt": "Full question to send if clicked" }} }} }}
9. "Callout": {{ "id", "component": "Callout", "title": "Short heading", "body": "Clear explanation (supports **bold** and `code`)", "tone": "tip"|"analogy"|"warning"|"takeaway" }}
10. "Steps": {{ "id", "component": "Steps", "title": "Optional heading", "steps": [{{ "title": "Step 1", "detail": "Why it happens" }}] }}
11. "Compare": {{ "id", "component": "Compare", "leftTitle": "Concept A", "leftPoints": ["..."], "rightTitle": "Concept B", "rightPoints": ["..."] }}
12. "Flashcard": {{ "id", "component": "Flashcard", "front": "Term or prompt", "back": "Clear definition/answer", "hint": "Optional memory hook" }}
13. "Reveal": {{ "id", "component": "Reveal", "triggerLabel": "Peek at a hint", "content": "Hidden helpful note", "tone": "hint"|"answer"|"detail" }}
14. "MiniQuiz": {{ "id", "component": "MiniQuiz", "question": "Quick practice check?", "options": ["A", "B", "C"], "correctIndex": 0, "explanation": "Why A is correct." }}
15. "CodeBlock": {{ "id", "component": "CodeBlock", "language": "rust", "code": "let x = 1;", "caption": "Optional note" }}
16. "ActionChips": {{ "id", "component": "ActionChips", "chips": [{{ "label": "Show analogy", "action": {{ "name": "show_analogy", "context": {{ "prompt": "Give me a concrete analogy for this." }} }} }}] }}

=== DESIGN GUIDELINES ===
- Keep replies focused, scannable, and joyful: typically 2 to 4 purposeful components inside `"root"` (never clutter).
- Pick the best interactive widget for the learner's question:
  - Conceptual confusion -> `Text` + `Callout` (analogy/tip) or `Compare`
  - Process / "how does X work" -> `Steps` + `CodeBlock` (if coding/syntax topic)
  - Practice request / `quiz_me` action -> `MiniQuiz` (never duplicate the exact active locked exercise answer if spoiler guard is active!)
  - Memory / definition request -> `Flashcard`
  - Hint request while spoiler guard is active -> `Text` nudge + `Reveal` (`tone: "hint"`)
- Almost always finish with an `ActionChips` component offering 2–3 helpful next actions tailored to what you just explained."#
    )
}
