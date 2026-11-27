export interface A2uiPathBinding {
  '@path': string;
}

export type DynamicString = string | A2uiPathBinding;

export interface A2uiAction {
  name: string;
  context?: Record<string, unknown>;
}

export interface A2uiUserAction {
  name: string;
  surfaceId: string;
  sourceComponentId: string;
  context: Record<string, unknown>;
}

export interface A2uiStepItem {
  title: string;
  detail: string;
}

export interface A2uiActionChipItem {
  label: string;
  action: A2uiAction;
}

export interface A2uiBaseComponent {
  id: string;
  component: string;
}

export interface ColumnComponent extends A2uiBaseComponent {
  component: 'Column';
  gap?: 'sm' | 'md';
  children?: string[];
}

export interface RowComponent extends A2uiBaseComponent {
  component: 'Row';
  wrap?: boolean;
  gap?: 'sm' | 'md';
  children?: string[];
}

export interface CardComponent extends A2uiBaseComponent {
  component: 'Card';
  variant?: 'default' | 'highlight' | 'tip' | 'warning' | 'analogy';
  child?: string;
  children?: string[];
}

export interface TextComponent extends A2uiBaseComponent {
  component: 'Text';
  text: DynamicString;
  variant?: 'h3' | 'h4' | 'body' | 'caption' | 'code';
}

export interface BadgeComponent extends A2uiBaseComponent {
  component: 'Badge';
  label: DynamicString;
  tone?: 'green' | 'blue' | 'gold' | 'purple' | 'coral';
}

export interface DividerComponent extends A2uiBaseComponent {
  component: 'Divider';
  label?: string;
}

export interface ListComponent extends A2uiBaseComponent {
  component: 'List';
  items: string[];
  ordered?: boolean;
}

export interface ButtonComponent extends A2uiBaseComponent {
  component: 'Button';
  label: DynamicString;
  variant?: 'primary' | 'secondary' | 'gold' | 'ghost';
  action: A2uiAction;
}

export interface CalloutComponent extends A2uiBaseComponent {
  component: 'Callout';
  title: string;
  body: string;
  tone?: 'tip' | 'analogy' | 'warning' | 'takeaway';
}

export interface StepsComponent extends A2uiBaseComponent {
  component: 'Steps';
  title?: string;
  steps: A2uiStepItem[];
}

export interface CompareComponent extends A2uiBaseComponent {
  component: 'Compare';
  leftTitle: string;
  leftPoints: string[];
  rightTitle: string;
  rightPoints: string[];
}

export interface FlashcardComponent extends A2uiBaseComponent {
  component: 'Flashcard';
  front: string;
  back: string;
  hint?: string;
}

export interface RevealComponent extends A2uiBaseComponent {
  component: 'Reveal';
  triggerLabel: string;
  content: string;
  tone?: 'hint' | 'answer' | 'detail';
}

export interface MiniQuizComponent extends A2uiBaseComponent {
  component: 'MiniQuiz';
  question: string;
  options: string[];
  correctIndex: number;
  explanation?: string;
}

export interface CodeBlockComponent extends A2uiBaseComponent {
  component: 'CodeBlock';
  language?: string;
  code: string;
  caption?: string;
}

export interface ActionChipsComponent extends A2uiBaseComponent {
  component: 'ActionChips';
  chips: A2uiActionChipItem[];
}

export type A2uiComponent =
  | ColumnComponent
  | RowComponent
  | CardComponent
  | TextComponent
  | BadgeComponent
  | DividerComponent
  | ListComponent
  | ButtonComponent
  | CalloutComponent
  | StepsComponent
  | CompareComponent
  | FlashcardComponent
  | RevealComponent
  | MiniQuizComponent
  | CodeBlockComponent
  | ActionChipsComponent;

export interface CreateSurfacePayload {
  surfaceId: string;
  catalogId: string;
  rootId: string;
  dataModel: Record<string, unknown>;
  components: A2uiComponent[];
}

export interface UpdateComponentsPayload {
  surfaceId: string;
  components: A2uiComponent[];
}

export interface UpdateDataModelPayload {
  surfaceId: string;
  path?: string;
  value: unknown;
}

export interface DeleteSurfacePayload {
  surfaceId: string;
}

export interface A2uiMessage {
  version: string;
  createSurface?: CreateSurfacePayload;
  updateComponents?: UpdateComponentsPayload;
  updateDataModel?: UpdateDataModelPayload;
  deleteSurface?: DeleteSurfacePayload;
}

export interface A2uiSurfaceState {
  surfaceId: string;
  catalogId: string;
  rootId: string;
  dataModel: Record<string, unknown>;
  components: Record<string, A2uiComponent>;
}
