export interface UserProfile {
  id: string;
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
  created_at: string;
}

export interface AdminUserSummary {
  id: string;
  username: string;
  email: string;
  display_name: string;
  is_admin: boolean;
  ai_approved: boolean;
  total_xp: number;
  topics_created: number;
  created_at: string;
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

export interface ConceptCard {
  id: string;
  title: string;
  body: string;
  key_takeaway: string;
  mnemonic?: string | null;
  example?: string | null;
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
}

export interface MatchPairsExercise {
  type: 'match_pairs';
  id: string;
  prompt: string;
  pairs: MatchPair[];
  explanation: string;
  misconception_note: string;
  hint?: string | null;
}

export interface OrderSequenceExercise {
  type: 'order_sequence';
  id: string;
  prompt: string;
  items: string[];
  explanation: string;
  misconception_note: string;
  hint?: string | null;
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

export interface LevelDto {
  id: string;
  unit_id: string;
  order_index: number;
  title: string;
  subtitle: string;
  level_type: 'lesson' | 'practice' | 'boss_review';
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
}

export interface UnitDto {
  id: string;
  order_index: number;
  title: string;
  description: string;
  color_theme: string;
  learning_objectives: string[];
  generation_status: 'pending' | 'generating' | 'ready' | 'failed';
  generation_error: string | null;
  levels: LevelDto[];
}

export interface TopicSummary {
  id: string;
  creator_id: string;
  creator_username: string;
  role: 'owner' | 'shared';
  title: string;
  prompt: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  learning_goal: string;
  activity_mode: ActivityMode;
  document_count: number;
  generation_status: 'generating' | 'ready' | 'partial_failed';
  share_code: string;
  share_link_enabled: boolean;
  is_public: boolean;
  published_at: string | null;
  tags: string[];
  total_units: number;
  ready_units: number;
  total_levels: number;
  levels_completed: number;
  total_xp: number;
  total_score: number;
  due_mistakes_count: number;
  last_played_at: string | null;
  created_at: string;
}

export interface TopicDetail {
  id: string;
  creator_id: string;
  creator_username: string;
  role: 'owner' | 'shared';
  title: string;
  prompt: string;
  description: string;
  difficulty: string;
  icon_emoji: string;
  accent_color: string;
  learning_goal: string;
  activity_mode: ActivityMode;
  generation_status: 'generating' | 'ready' | 'partial_failed';
  share_code: string;
  share_link_enabled: boolean;
  is_public: boolean;
  published_at: string | null;
  tags: string[];
  enrollment_xp: number;
  enrollment_score: number;
  levels_completed: number;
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
  document_count: number;
  generation_status: 'generating' | 'ready' | 'partial_failed';
  total_units: number;
  ready_units: number;
  total_levels: number;
  learners_count: number;
  tags: string[];
  already_enrolled: boolean;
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
