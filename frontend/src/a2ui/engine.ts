import type { TutorStepContext } from '../types';
import type {
  A2uiComponent,
  A2uiMessage,
  A2uiPathBinding,
  A2uiSurfaceState,
  DynamicString,
} from './types';

function isPathBinding(val: unknown): val is A2uiPathBinding {
  return (
    typeof val === 'object' &&
    val !== null &&
    '@path' in val &&
    typeof (val as A2uiPathBinding)['@path'] === 'string'
  );
}

export function resolvePointer(
  dataModel: Record<string, unknown>,
  pointer: string,
): unknown {
  const clean = pointer.startsWith('/') ? pointer.slice(1) : pointer;
  if (!clean) return dataModel;

  const segments = clean.split('/').map((s) => s.replace(/~1/g, '/').replace(/~0/g, '~'));
  let cur: unknown = dataModel;
  for (const seg of segments) {
    if (cur && typeof cur === 'object' && seg in (cur as Record<string, unknown>)) {
      cur = (cur as Record<string, unknown>)[seg];
    } else {
      return undefined;
    }
  }
  return cur;
}

export function setPointer(
  dataModel: Record<string, unknown>,
  pointer: string,
  value: unknown,
): void {
  const clean = pointer.startsWith('/') ? pointer.slice(1) : pointer;
  if (!clean) return;

  const segments = clean.split('/').map((s) => s.replace(/~1/g, '/').replace(/~0/g, '~'));
  let cur: Record<string, unknown> = dataModel;
  for (let i = 0; i < segments.length - 1; i++) {
    const seg = segments[i];
    if (!cur[seg] || typeof cur[seg] !== 'object' || Array.isArray(cur[seg])) {
      cur[seg] = {};
    }
    cur = cur[seg] as Record<string, unknown>;
  }
  cur[segments[segments.length - 1]] = value;
}

export function resolveDynamicString(
  val: DynamicString | undefined | null,
  dataModel: Record<string, unknown>,
): string {
  if (val === undefined || val === null) return '';
  if (typeof val === 'string') return val;
  if (isPathBinding(val)) {
    const resolved = resolvePointer(dataModel, val['@path']);
    if (resolved === undefined || resolved === null) return '';
    return typeof resolved === 'string' ? resolved : JSON.stringify(resolved);
  }
  return String(val);
}

export function resolveActionContext(
  context: Record<string, unknown> | undefined,
  dataModel: Record<string, unknown>,
): Record<string, unknown> {
  if (!context) return {};
  const out: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(context)) {
    if (isPathBinding(v)) {
      out[k] = resolvePointer(dataModel, v['@path']);
    } else {
      out[k] = v;
    }
  }
  return out;
}

function clonePlain<T>(val: T): T {
  if (val === null || val === undefined || typeof val !== 'object') {
    return val;
  }
  try {
    return JSON.parse(JSON.stringify(val)) as T;
  } catch {
    return val;
  }
}

export function applyA2uiMessages(
  surfaces: Record<string, A2uiSurfaceState>,
  messages: A2uiMessage[],
): void {
  for (const msg of messages) {
    if (msg.createSurface) {
      const cs = msg.createSurface;
      const compMap: Record<string, A2uiComponent> = {};
      for (const comp of cs.components || []) {
        if (comp && comp.id) {
          compMap[comp.id] = clonePlain(comp);
        }
      }
      const fallbackRoot = compMap['root'] ? 'root' : Object.keys(compMap)[0] || 'root';
      const resolvedRootId =
        cs.rootId && compMap[cs.rootId] ? cs.rootId : fallbackRoot;
      const plainData = clonePlain(cs.dataModel || {});
      surfaces[cs.surfaceId] = {
        surfaceId: cs.surfaceId,
        catalogId: cs.catalogId,
        rootId: resolvedRootId,
        dataModel:
          plainData && typeof plainData === 'object' && !Array.isArray(plainData)
            ? plainData
            : {},
        components: compMap,
      };
    }

    if (msg.updateComponents) {
      const uc = msg.updateComponents;
      const surface = surfaces[uc.surfaceId];
      if (surface) {
        for (const comp of uc.components || []) {
          if (comp && comp.id) {
            surface.components[comp.id] = clonePlain(comp);
          }
        }
      }
    }

    if (msg.updateDataModel) {
      const ud = msg.updateDataModel;
      const surface = surfaces[ud.surfaceId];
      if (surface) {
        if (!ud.path || ud.path === '/') {
          const cloned = clonePlain(ud.value);
          if (cloned && typeof cloned === 'object' && !Array.isArray(cloned)) {
            surface.dataModel = cloned as Record<string, unknown>;
          }
        } else {
          setPointer(surface.dataModel, ud.path, clonePlain(ud.value));
        }
      }
    }

    if (msg.deleteSurface) {
      delete surfaces[msg.deleteSurface.surfaceId];
    }
  }
}

export function buildWelcomeSurface(opts: {
  topicTitle?: string;
  levelTitle?: string | null;
  stepContext?: TutorStepContext | null;
}): A2uiMessage[] {
  const kind = opts.stepContext?.kind || 'topic';
  const stageName = opts.levelTitle || opts.topicTitle || 'this topic';

  let title = `Exploring ${stageName}`;
  let body =
    'Ask me anything! I can break down tricky ideas with analogies, step-by-step walkthroughs, flashcards, or quick practice checks.';
  let chips: Array<{ label: string; name: string; prompt: string }> = [];

  if (kind === 'concept') {
    title = opts.stepContext?.label || 'Concept Deep Dive';
    body =
      'Need this concept from a fresh angle? Tap a quick action below or type your own question.';
    chips = [
      {
        label: 'Explain more simply',
        name: 'explain_simpler',
        prompt: 'Explain this concept more simply with a concrete everyday analogy.',
      },
      {
        label: 'Another example',
        name: 'show_analogy',
        prompt: 'Give me another clear real-world example of this concept.',
      },
      {
        label: 'Quick check quiz',
        name: 'quiz_me',
        prompt: 'Give me a quick mini quiz to check if I understood this concept.',
      },
    ];
  } else if (kind === 'exercise' || kind === 'review') {
    if (opts.stepContext?.checked) {
      title = opts.stepContext.wasCorrect ? 'Nice work! Want to dig deeper?' : 'Let’s unpack this one!';
      body =
        'I can walk through why the answer works, compare the confusing options, or give you a memory hook.';
      chips = [
        {
          label: 'Why is this right?',
          name: 'ask_followup',
          prompt: 'Walk me through why the correct answer works step by step.',
        },
        {
          label: 'Avoid this trap',
          name: 'ask_followup',
          prompt: 'Compare the common misconception with the right rule so I do not mix them up.',
        },
        {
          label: 'Quiz me again',
          name: 'quiz_me',
          prompt: 'Give me a fresh quick mini quiz on this exact idea.',
        },
      ];
    } else {
      title = 'Stuck on this challenge?';
      body =
        'I will clarify the concept and give you a spoiler-safe nudge without giving away the answer.';
      chips = [
        {
          label: 'Spoiler-free hint',
          name: 'ask_followup',
          prompt: 'Give me a gentle spoiler-free hint to help me reason through this question.',
        },
        {
          label: 'Clarify key terms',
          name: 'explain_simpler',
          prompt: 'Clarify the key concepts and terms needed to solve this exercise.',
        },
        {
          label: 'Step-by-step approach',
          name: 'step_by_step',
          prompt: 'Show me a step-by-step strategy for thinking about this problem without revealing the final answer.',
        },
      ];
    }
  } else {
    chips = [
      {
        label: 'Summarize this topic',
        name: 'ask_followup',
        prompt: 'Give me a concise big-picture overview of what this topic covers.',
      },
      {
        label: 'What to focus on',
        name: 'step_by_step',
        prompt: 'What are the most important foundational ideas I should focus on first?',
      },
      {
        label: 'Make a flashcard',
        name: 'ask_followup',
        prompt: 'Create a quick study flashcard for a core idea in this topic.',
      },
    ];
  }

  return [
    {
      version: '1.0',
      createSurface: {
        surfaceId: 'welcome-surface',
        catalogId: 'https://brainsprout.app/a2ui/catalog/v1',
        rootId: 'root',
        dataModel: {},
        components: [
          {
            id: 'root',
            component: 'Column',
            gap: 'md',
            children: ['welcome-callout', 'welcome-chips'],
          },
          {
            id: 'welcome-callout',
            component: 'Callout',
            title,
            body,
            tone: 'tip',
          },
          {
            id: 'welcome-chips',
            component: 'ActionChips',
            chips: chips.map((c) => ({
              label: c.label,
              action: {
                name: c.name,
                context: { prompt: c.prompt },
              },
            })),
          },
        ],
      },
    },
  ];
}
