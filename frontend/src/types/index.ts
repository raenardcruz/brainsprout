export type LearnerAgeBand = 'ages_6_8' | 'ages_9_11' | 'ages_12_14' | 'general';
export type PracticeMode = 'cozy' | 'challenge';
export type AccountRole = 'admin' | 'teacher' | 'parent' | 'student';
export type AllowedGameMode = 'quest_path' | 'island_mode' | 'both';
export type StudentLibraryAccess = 'disabled' | 'account_only' | 'account_and_public';
export type TopicVisibility = 'private' | 'account' | 'public';

export interface AccountMembership {
  account_id: string;
  account_name: string;
  role: AccountRole;
  ai_approved: boolean;
  account_ai_enabled: boolean;
  account_invites_enabled: boolean;
  allowed_game_mode: AllowedGameMode;
  student_library_access: StudentLibraryAccess;
}

export interface UserProfile {
  id: string;
  account_id: string;
  account_name: string;
  role: AccountRole;
  account_ai_enabled: boolean;
  account_invites_enabled: boolean;
  allowed_game_mode: AllowedGameMode;
  student_library_access: StudentLibraryAccess;
  accounts: AccountMembership[];
  username: string;
  email: string;
  display_name: string;
  is_admin: boolean;
  ai_approved: boolean;
  total_xp: number;
  current_streak: number;
  longest_streak: number;
  last_active_date: string | null;
  hearts: number;
  daily_xp_goal: number;
  sound_enabled: boolean;
  sound_volume: number;
  review_streak: number;
  bgm_enabled: boolean;
  bgm_volume: number;
  preferred_game_mode: 'quest' | 'island';
  learner_age_band: LearnerAgeBand;
  practice_mode: PracticeMode;
  weekly_streak_goal: number;
  weekly_active_days: number;
  streak_freezes_remaining: number;
  created_at: string;
}

export interface AdminUserSummary {
  id: string;
  account_id: string;
  role: AccountRole;
  username: string;
  email: string;
  display_name: string;
  is_admin: boolean;
  ai_approved: boolean;
  total_xp: number;
  topics_created: number;
  created_at: string;
}

export interface AccountRow {
  id: string;
  name: string;
  ai_enabled: boolean;
  invites_enabled: boolean;
  allowed_game_mode: AllowedGameMode;
  student_library_access: StudentLibraryAccess;
  created_at: string;
  updated_at: string;
}

export interface AdminAccountSummary {
  id: string;
  name: string;
  ai_enabled: boolean;
  invites_enabled: boolean;
  allowed_game_mode: AllowedGameMode;
  student_library_access: StudentLibraryAccess;
  members_count: number;
  students_count: number;
  topics_count: number;
  admin_username: string | null;
  admin_email: string | null;
  created_at: string;
  updated_at: string;
}

export interface AccountInvite {
  id: string;
  account_id: string;
  code: string;
  role: AccountRole;
  created_by_user_id: string;
  max_uses: number | null;
  uses_count: number;
  expires_at: string | null;
  created_at: string;
}

export interface InvitePreview {
  code: string;
  account_id: string;
  account_name: string;
  role: AccountRole;
  valid: boolean;
  reason: string | null;
}

export interface ParentStudentLink {
  id: string;
  account_id: string;
  parent_id: string;
  parent_username: string;
  parent_display_name: string;
  student_id: string;
  student_username: string;
  student_display_name: string;
  created_at: string;
}

export interface StudentSummary {
  id: string;
  username: string;
  display_name: string;
  email: string;
  total_xp: number;
  current_streak: number;
}

export interface AiModel {
  id: string;
  model_id: string;
  display_name: string;
  model_type: 'text' | 'image';
  notes: string;
  created_at: string;
}

export interface DiscoveredModel {
  model_id: string;
  display_name: string;
  suggested_type: 'text' | 'image';
  description: string;
  already_registered: boolean;
}

export interface AppSettings {
  is_admin: boolean;
  has_gemini_api_key: boolean;
  gemini_api_key_hint: string | null;
  using_env_gemini_fallback: boolean;
  active_text_model_id: string;
  active_image_model_id: string;
  image_generation_mode: 'auto' | 'off';
  max_images_per_unit: number;
  image_storage_provider: 'local' | 'r2';
  r2_account_id: string | null;
  r2_bucket_name: string | null;
  has_r2_credentials: boolean;
  r2_access_key_id_hint: string | null;
  r2_secret_access_key_hint: string | null;
  r2_public_base_url: string | null;
  updated_at: string;
}

export interface MediaAttachment {
  kind: 'image' | 'audio' | 'video' | 'code';
  url?: string | null;
  caption?: string | null;
  alt?: string | null;
  code?: string | null;
  language?: string | null;
}

export type ContentBlock =
  | { type: 'heading'; id: string; text: string; level: number }
  | { type: 'text'; id: string; content: string }
  | { type: 'code'; id: string; code: string; language: string; filename?: string | null; caption?: string | null }
  | { type: 'image'; id: string; url: string; alt?: string | null; caption?: string | null }
  | { type: 'audio'; id: string; url: string; title?: string | null; caption?: string | null }
  | { type: 'video'; id: string; url: string; title?: string | null; caption?: string | null; provider?: string | null }
  | { type: 'callout'; id: string; variant: 'takeaway' | 'mnemonic' | 'tip' | 'warning' | 'example' | string; title?: string | null; content: string }
  | { type: 'divider'; id: string };

export interface ConceptCard {
  id: string;
  title: string;
  body: string;
  key_takeaway: string;
  mnemonic?: string | null;
  example?: string | null;
  blocks?: ContentBlock[];
}

export interface MatchPair {
  left: string;
  right: string;
}

export interface MultipleChoiceExercise {
  type: 'multiple_choice';
  id: string;
  prompt: string;
  options: string[];
  correct_index: number;
  explanation: string;
  misconception_note: string;
  hint?: string | null;
  media?: MediaAttachment | null;
}

export interface FillBlankExercise {
  type: 'fill_blank';
  id: string;
  prompt: string;
  sentence_parts: string[];
  correct_answers: string[];
  word_bank: string[];
  explanation: string;
  misconception_note: string;
  hint?: string | null;
  media?: MediaAttachment | null;
}

export interface MatchPairsExercise {
  type: 'match_pairs';
  id: string;
  prompt: string;
  pairs: MatchPair[];
  explanation: string;
  misconception_note: string;
  hint?: string | null;
  media?: MediaAttachment | null;
}

export interface OrderSequenceExercise {
  type: 'order_sequence';
  id: string;
  prompt: string;
  items: string[];
  explanation: string;
  misconception_note: string;
  hint?: string | null;
  media?: MediaAttachment | null;
}

export type ActivityMode = 'auto' | 'hands_on' | 'quiz_only';

export interface TopicDocumentMeta {
  id: string;
  filename: string;
  mime_type: string;
  size_bytes: number;
}

export interface TopicDocumentUploadInput {
  filename: string;
  mime_type: string;
  content_base64: string;
}

export interface TrueFalseSpotExercise {
  type: 'true_false_spot';
  id: string;
  prompt: string;
  statement: string;
  is_true: boolean;
  flawed_segment?: string | null;
  correction?: string | null;
  explanation: string;
  misconception_note: string;
  hint?: string | null;
  media?: MediaAttachment | null;
}

export interface GuidedActivityExercise {
  type: 'guided_activity';
  id: string;
  prompt: string;
  category: string;
  instruction: string;
  steps: string[];
  starter_code?: string | null;
  language?: string | null;
  expected_output?: string | null;
  estimated_minutes?: number | null;
  explanation: string;
  misconception_note: string;
  hint?: string | null;
  media?: MediaAttachment | null;
}

export type Exercise =
  | MultipleChoiceExercise
  | FillBlankExercise
  | MatchPairsExercise
  | OrderSequenceExercise
  | TrueFalseSpotExercise
  | GuidedActivityExercise;

export interface LevelContentJson {
  concept_cards: ConceptCard[];
  exercises: Exercise[];
}

export type BiomeType = 'meadow' | 'autumn' | 'tropical' | 'alpine';

export interface LevelDto {
  id: string;
  unit_id: string;
  order_index: number;
  title: string;
  subtitle: string;
  level_type: 'lesson' | 'practice' | 'boss_review';
  difficulty: 'easy' | 'medium' | 'hard';
  xp_reward: number;
  needs_image: boolean;
  image_prompt: string | null;
  image_url: string | null;
  image_status: 'none' | 'pending' | 'ready' | 'failed';
  content_json: LevelContentJson | null;
  unlocked: boolean;
  completed: boolean;
  best_score: number;
  best_accuracy: number;
  stars: number;
  xp_earned: number;
  attempts: number;
  island_reward_claimed: boolean;
}

export interface QualityReport {
  overall_score: number;
  relevance_score: number;
  grounding_score: number;
  pedagogy_score: number;
  safety_score: number;
  structural_score: number;
  passed: boolean;
  issues: string[];
  summary: string;
  retried: boolean;
}

export interface GenerationStepState {
  key: string;
  label: string;
  status: 'pending' | 'in_progress' | 'done' | 'warning' | 'failed';
  detail: string;
  elapsed_ms: number | null;
}

export interface GenerationJobSnapshot {
  job_id: string;
  status: 'running' | 'completed' | 'failed';
  progress_percent: number;
  current_step: string;
  steps: GenerationStepState[];
  quality_report: QualityReport | null;
  topic_id: string | null;
  error: string | null;
}

export interface UnitDto {
  id: string;
  order_index: number;
  title: string;
  description: string;
  color_theme: string;
  building_type: string;
  learning_objectives: string[];
  generation_status: 'pending' | 'generating' | 'ready' | 'failed';
  generation_stage?: string;
  generation_error: string | null;
  quality_score?: number | null;
  quality_report?: QualityReport | null;
  levels: LevelDto[];
}

export interface TopicSummary {
  id: string;
  creator_id: string;
  creator_username: string;
  role: 'owner' | 'shared' | 'assigned';
  title: string;
  prompt: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  learning_goal: string;
  activity_mode: ActivityMode;
  biome: BiomeType;
  age_band?: LearnerAgeBand;
  source_type: 'ai' | 'manual' | 'imported';
  document_count: number;
  generation_status: 'generating' | 'ready' | 'partial_failed';
  quality_score?: number | null;
  quality_report?: QualityReport | null;
  share_code: string;
  share_link_enabled: boolean;
  is_public: boolean;
  visibility?: TopicVisibility;
  published_at: string | null;
  tags: string[];
  total_units: number;
  ready_units: number;
  total_levels: number;
  levels_completed: number;
  total_xp: number;
  total_score: number;
  island_wood: number;
  island_stone: number;
  island_shields: number;
  due_mistakes_count: number;
  last_played_at: string | null;
  created_at: string;
}

export interface TopicDetail {
  id: string;
  creator_id: string;
  creator_username: string;
  role: 'owner' | 'shared' | 'assigned';
  title: string;
  prompt: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  learning_goal: string;
  activity_mode: ActivityMode;
  biome: BiomeType;
  age_band?: LearnerAgeBand;
  source_type: 'ai' | 'manual' | 'imported';
  generation_status: 'generating' | 'ready' | 'partial_failed';
  quality_score?: number | null;
  quality_report?: QualityReport | null;
  share_code: string;
  share_link_enabled: boolean;
  is_public: boolean;
  visibility?: TopicVisibility;
  published_at: string | null;
  tags: string[];
  enrollment_xp: number;
  enrollment_score: number;
  levels_completed: number;
  island_wood: number;
  island_stone: number;
  island_shields: number;
  due_mistakes_count: number;
  documents: TopicDocumentMeta[];
  units: UnitDto[];
}

export interface SubmitLevelResult {
  xp_earned: number;
  score_earned: number;
  stars: number;
  user_total_xp: number;
  current_streak: number;
  longest_streak: number;
  hearts: number;
  queued_mistakes: number;
  wood_reward: number;
  stone_reward: number;
  shield_reward: number;
  reward_newly_claimed: boolean;
  unit_completed: boolean;
  island_wood: number;
  island_stone: number;
  island_shields: number;
  weekly_active_days: number;
  weekly_streak_goal: number;
  streak_freezes_remaining: number;
  streak_freeze_used: boolean;
}

export interface CopilotActivityDay {
  date: string;
  weekday: string;
  active: boolean;
  xp_earned: number;
  levels_completed: number;
}

export interface CopilotTrickyConcept {
  mistake_id: string;
  topic_id: string;
  topic_title: string;
  level_id: string;
  level_title: string;
  exercise_type: string;
  prompt: string;
  explanation: string;
  misconception_note: string;
  times_missed: number;
  times_reviewed: number;
  due_now: boolean;
}

export interface CopilotTopicBreakdown {
  topic_id: string;
  title: string;
  icon_emoji: string;
  age_band: LearnerAgeBand;
  levels_completed: number;
  total_levels: number;
  avg_accuracy: number;
  tricky_count: number;
  foggy_units: number;
  fog_shield_until: string | null;
}

export interface CopilotInsights {
  learner_id: string;
  display_name: string;
  username: string;
  learner_age_band: LearnerAgeBand;
  practice_mode: PracticeMode;
  current_streak: number;
  weekly_active_days: number;
  weekly_streak_goal: number;
  streak_freezes_remaining: number;
  total_xp: number;
  total_levels_completed: number;
  average_accuracy: number;
  active_fog_units: number;
  activity_days: CopilotActivityDay[];
  tricky_concepts: CopilotTrickyConcept[];
  topic_breakdown: CopilotTopicBreakdown[];
}

export interface MistakeReviewItem {
  id: string;
  topic_id: string;
  level_id: string;
  exercise_id: string;
  exercise_snapshot: Exercise;
  times_missed: number;
  times_reviewed: number;
  interval_days: number;
  next_review_at: string;
  topic_title: string | null;
  level_title: string | null;
}

export interface PendingShareInvite {
  share_id: string;
  topic_id: string;
  topic_title: string;
  topic_description: string;
  icon_emoji: string;
  difficulty: string;
  shared_by_username: string;
  shared_by_display_name: string;
  created_at: string;
}

export interface TopicShareEntry {
  id: string;
  topic_id: string;
  shared_with_user_id: string;
  shared_with_username: string;
  shared_with_display_name: string;
  status: string;
  created_at: string;
}

export interface TopicSharesResponse {
  share_code: string;
  share_link_enabled: boolean;
  direct_shares: TopicShareEntry[];
}

export interface SharePreview {
  topic_id: string;
  title: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  creator_username: string;
  creator_display_name: string;
  total_units: number;
  total_levels: number;
  already_enrolled: boolean;
}

export interface TutorStepContext {
  kind: 'topic' | 'concept' | 'exercise' | 'review';
  id?: string;
  index?: number;
  label: string;
  checked?: boolean;
  wasCorrect?: boolean;
}

export interface TutorChatTurn {
  id: string;
  role: 'user' | 'assistant';
  text: string;
  a2uiMessages?: import('../a2ui/types').A2uiMessage[];
  model?: string;
  timestamp: number;
}

export interface LevelUpdatePayload {
  level_id: string;
  content_json: LevelContentJson;
  target_kind: 'exercise' | 'concept_card' | string;
  target_id: string;
  reason: string;
}

export interface AskTutorResponse {
  plain_summary: string;
  a2ui_messages: import('../a2ui/types').A2uiMessage[];
  model: string;
  level_update?: LevelUpdatePayload | null;
}

export interface PublicTopic {
  id: string;
  creator_id: string;
  creator_username: string;
  creator_display_name: string;
  title: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  learning_goal: string;
  activity_mode: ActivityMode;
  biome: BiomeType;
  document_count: number;
  generation_status: 'generating' | 'ready' | 'partial_failed';
  total_units: number;
  ready_units: number;
  total_levels: number;
  learners_count: number;
  tags: string[];
  already_enrolled: boolean;
  visibility?: TopicVisibility;
  published_at: string | null;
  created_at: string;
}

export interface TagSummary {
  name: string;
  topic_count: number;
}

export interface PublicLibraryResponse {
  topics: PublicTopic[];
  available_tags: TagSummary[];
}

export interface ProposedChangePreview {
  scope: 'topic' | 'unit' | 'level' | string;
  action: 'update' | 'add' | string;
  target_label: string;
  details: string[];
}

export interface TopicEditProposal {
  summary: string;
  rationale: string;
  topic_updates?: Record<string, unknown> | null;
  unit_edits?: Record<string, unknown>[];
  level_edits?: Record<string, unknown>[];
}

export interface SuggestTopicImprovementResponse {
  proposal: TopicEditProposal;
  changes: ProposedChangePreview[];
  model: string;
}

export interface ApplyTopicImprovementResponse {
  ok: boolean;
  summary: string;
  applied_changes: ProposedChangePreview[];
}

export interface MediaAssetDto {
  id: string;
  media_type: 'image' | 'audio' | 'video';
  original_filename: string;
  mime_type: string;
  size_bytes: number;
  url: string;
  created_at: string;
}

export interface PortableTopicJson {
  schema_version: number;
  title: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  biome: BiomeType;
  learning_goal: string;
  activity_mode: ActivityMode;
  tags: string[];
  units: {
    order_index: number;
    title: string;
    description: string;
    color_theme: string;
    building_type: string;
    learning_objectives: string[];
    levels: {
      order_index: number;
      title: string;
      subtitle: string;
      level_type: 'lesson' | 'practice' | 'boss_review';
      difficulty: 'easy' | 'medium' | 'hard';
      xp_reward: number;
      image_url?: string | null;
      content_json: LevelContentJson | null;
    }[];
  }[];
}

// --- 3D Archipelago & Island Types ---

export interface IslandLevelSummaryDto {
  id: string;
  unit_id: string;
  order_index: number;
  title: string;
  subtitle: string;
  level_type: 'lesson' | 'practice' | 'boss_review';
  difficulty: 'easy' | 'medium' | 'hard';
  xp_reward: number;
  reward_type: 'wood' | 'stone' | 'shield' | string;
  reward_amount: number;
  completed: boolean;
  best_score: number;
  best_accuracy: number;
  stars: number;
  attempts: number;
  island_reward_claimed: boolean;
  unlocked: boolean;
}

export interface IslandUnitDto {
  id: string;
  topic_id: string;
  order_index: number;
  title: string;
  description: string;
  color_theme: string;
  building_type: string;
  status: 'built' | 'ready' | 'locked';
  generation_status: string;
  position_x: number;
  position_y: number;
  position_z: number;
  upgrade_level: number;
  mastery_level: number;
  last_reviewed_at: string | null;
  next_review_at: string | null;
  is_foggy: boolean;
  fog_intensity: number;
  overdue_hours: number;
  due_mistakes_count: number;
  levels_total: number;
  levels_completed: number;
  levels: IslandLevelSummaryDto[];
}

export interface IslandStructureDto {
  id: string;
  topic_id: string;
  title: string;
  summary_content: string;
  building_type: string;
  custom_model_id: string | null;
  custom_model_url: string | null;
  custom_model_scale: number | null;
  custom_model_y_offset: number | null;
  position_x: number;
  position_y: number;
  position_z: number;
  wood_cost: number;
  stone_cost: number;
}

export interface IslandDecorItem {
  id: string;
  topic_id: string;
  asset_type: string;
  position_x: number;
  position_y: number;
  position_z: number;
  rotation_y: number;
  scale: number;
}

export interface IslandTopicDto {
  id: string;
  role: 'owner' | 'shared' | 'assigned';
  title: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  biome: BiomeType;
  is_public: boolean;
  tags: string[];
  island_wood: number;
  island_stone: number;
  island_shields: number;
  fog_shield_until?: string | null;
  position_x: number;
  position_z: number;
  sort_order: number;
  progress_percent: number;
  total_units: number;
  completed_units: number;
  total_levels: number;
  completed_levels: number;
  due_reviews_count: number;
  due_mistakes_count: number;
  units: IslandUnitDto[];
  structures: IslandStructureDto[];
  decor: IslandDecorItem[];
}

export interface ArchipelagoUserSummary {
  id: string;
  username: string;
  display_name: string;
  is_admin: boolean;
  ai_approved: boolean;
  total_xp: number;
  current_streak: number;
  review_streak: number;
  hearts: number;
}

export interface ArchipelagoStateResponse {
  server_time: string;
  user: ArchipelagoUserSummary;
  islands: IslandTopicDto[];
}

export interface BuiltInBlueprintDto {
  building_type: string;
  name: string;
  description: string;
  wood_cost: number;
  stone_cost: number;
}

export interface Custom3dModelDto {
  id: string;
  name: string;
  description: string;
  file_name: string;
  model_url: string;
  original_file_name: string;
  mime_type: string;
  file_size_bytes: number;
  wood_cost: number;
  stone_cost: number;
  scale: number;
  y_offset: number;
  created_at: string;
  updated_at: string;
}

export interface StructureCatalogResponse {
  built_in: BuiltInBlueprintDto[];
  custom_models: Custom3dModelDto[];
}

export interface UpgradeUnitResponse {
  unit_id: string;
  topic_id: string;
  upgrade_level: number;
  wood_spent: number;
  stone_spent: number;
  island_wood: number;
  island_stone: number;
}

export interface PublicReviewQuestionDto {
  id: string;
  prompt: string;
  options: string[];
  is_ai_generated: boolean;
}

export interface UnitReviewSetResponse {
  unit_id: string;
  topic_id: string;
  unit_title: string;
  summary_content: string;
  mastery_level: number;
  is_fresh: boolean;
  ai_provider: string;
  questions: PublicReviewQuestionDto[];
}

export interface SubmitUnitReviewResponse {
  unit_id: string;
  topic_id: string;
  passed: boolean;
  score_percent: number;
  correct_count: number;
  total_count: number;
  mastery_level: number;
  next_review_at: string | null;
  next_interval_days: number | null;
  fog_cleared: boolean;
  wood_reward: number;
  stone_reward: number;
  xp_reward: number;
  review_streak: number;
  island_wood: number;
  island_stone: number;
  island_shields: number;
  results: {
    question_id: string;
    selected_option: number;
    is_correct: boolean;
    explanation: string;
  }[];
}

export type PlacementModeDraft =
  | {
      mode: 'create-structure';
      title: string;
      summary_content: string;
      building_type: string;
      custom_model_id: string | null;
      custom_model_url: string | null;
      custom_model_scale: number | null;
      custom_model_y_offset: number | null;
      wood_cost: number;
      stone_cost: number;
    }
  | {
      mode: 'move-unit';
      unit: IslandUnitDto;
    }
  | {
      mode: 'move-structure';
      structure: IslandStructureDto;
    }
  | {
      mode: 'create-decor';
      asset_type: string;
      title: string;
      scale: number;
      rotation_y: number;
      snap_to_grid?: boolean;
      continuous?: boolean;
      source_tab?: 'landscape' | 'nature';
    }
  | {
      mode: 'move-decor';
      decor: IslandDecorItem;
      title: string;
      rotation_y: number;
    };
