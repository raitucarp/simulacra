// What each part of the guide looks like before a page says otherwise: the picture in its header
// and the level it is written for. A page overrides either with `illustration:` or `level:` in its
// frontmatter.
import type { IllustrationKey } from './illustrations';
import type { Level } from './levels';

export interface Section {
  illustration: IllustrationKey;
  level?: Level;
}

const home: Section = { illustration: 'splash/brand', level: 'beginner' };

/** Path below `/docs/` → section. The longest matching path wins. */
const sections: Record<string, Section> = {
  'getting-started': { illustration: 'import/drop', level: 'beginner' },
  'getting-started/first-launch': { illustration: 'guide/cheer', level: 'beginner' },
  'getting-started/the-window': { illustration: 'empty/inspector_idle', level: 'beginner' },
  'getting-started/first-steps': { illustration: 'guide/point', level: 'beginner' },

  concepts: { illustration: 'spot/ideas', level: 'beginner' },
  'concepts/local-first': { illustration: 'settings/privacy_data', level: 'beginner' },
  'concepts/networks': { illustration: 'engine_tool/read_network', level: 'beginner' },
  'concepts/posts-and-threads': { illustration: 'empty/no_posts', level: 'beginner' },
  'concepts/personas-and-agents': { illustration: 'settings/agents', level: 'beginner' },
  'concepts/autonomous-loop': { illustration: 'guide/think', level: 'comfortable' },
  'concepts/ai-engines': { illustration: 'settings/ai_models', level: 'comfortable' },
  'concepts/knowledge-vault': { illustration: 'spot/reading', level: 'beginner' },
  'concepts/meaning-search': { illustration: 'settings/embeddings', level: 'comfortable' },
  'concepts/beliefs-and-credence': { illustration: 'guide/think', level: 'expert' },
  'concepts/spaced-repetition': { illustration: 'spot/memory', level: 'comfortable' },

  tutorials: { illustration: 'guide/point', level: 'comfortable' },
  'tutorials/capture-your-thinking': { illustration: 'spot/writing', level: 'beginner' },
  'tutorials/forge-your-first-agent': { illustration: 'settings/agents', level: 'comfortable' },
  'tutorials/ground-a-network-in-a-book': { illustration: 'spot/reading', level: 'comfortable' },
  'tutorials/keep-your-claims-honest': { illustration: 'empty/review_done', level: 'expert' },
  'tutorials/map-an-argument': { illustration: 'spot/connections', level: 'expert' },
  'tutorials/study-from-your-posts': { illustration: 'spot/memory', level: 'comfortable' },
  'tutorials/run-a-debate': { illustration: 'spot/debate', level: 'expert' },
  'tutorials/back-up-and-restore': { illustration: 'settings/privacy_data', level: 'comfortable' },

  guides: { illustration: 'guide/read', level: 'comfortable' },
  'guides/shell': { illustration: 'empty/inspector_idle', level: 'beginner' },
  'guides/shell/workspaces': { illustration: 'stylistic_school/modernist', level: 'beginner' },
  'guides/shell/keyboard':{ illustration: 'settings/shortcuts', level: 'comfortable' },
  'guides/shell/notifications': { illustration: 'settings/notifications', level: 'beginner' },
  'guides/networks': { illustration: 'engine_tool/read_network', level: 'beginner' },
  'guides/composer': { illustration: 'spot/writing', level: 'beginner' },
  'guides/composer/locked-posts': { illustration: 'empty/capsule_sealed', level: 'comfortable' },
  'guides/posts': { illustration: 'empty/no_posts', level: 'beginner' },
  'guides/posts/symbols': { illustration: 'settings/symbols', level: 'comfortable' },
  'guides/post-tools': { illustration: 'settings/reading_writing', level: 'comfortable' },
  'guides/views': { illustration: 'empty/no_posts', level: 'comfortable' },
  'guides/views/finite-feed': { illustration: 'spot/calm', level: 'comfortable' },
  'guides/tasks': { illustration: 'settings/symbols', level: 'comfortable' },
  'guides/rules': { illustration: 'guides/rules', level: 'beginner' },
  'guides/text-studio': { illustration: 'lexical_field/craft', level: 'comfortable' },
  'guides/publications': { illustration: 'doc_kind/book', level: 'beginner' },
  'guides/vault': { illustration: 'empty/vault_empty', level: 'comfortable' },
  'guides/vault/import': { illustration: 'import/drop', level: 'comfortable' },
  'guides/search': { illustration: 'empty/no_results', level: 'comfortable' },
  'guides/versions': { illustration: 'spot/memory', level: 'beginner' },
  'guides/agents': { illustration: 'settings/agents', level: 'comfortable' },
  'guides/arena': { illustration: 'spot/debate', level: 'expert' },
  'guides/mind-graph': { illustration: 'spot/connections', level: 'comfortable' },
  'guides/insights': { illustration: 'settings/embeddings', level: 'expert' },
  'guides/thinking': { illustration: 'guide/think', level: 'expert' },
  'guides/canvas': { illustration: 'spot/atlas', level: 'beginner' },
  'guides/alchemy': { illustration: 'palace/kitchen', level: 'comfortable' },
  'guides/frames': { illustration: 'empty/frames_empty', level: 'beginner' },
  'guides/review': { illustration: 'spot/memory', level: 'comfortable' },
  'guides/journal': { illustration: 'spot/journal', level: 'beginner' },
  'guides/journal/mood': { illustration: 'empty/mood_empty', level: 'beginner' },
  'guides/journal/focus': { illustration: 'empty/focus_empty', level: 'beginner' },
  'guides/journal/capsules': { illustration: 'empty/capsule_sealed', level: 'beginner' },
  'guides/journal/privacy': { illustration: 'settings/privacy_data', level: 'beginner' },
  'guides/appearance': { illustration: 'settings/appearance', level: 'beginner' },
  'guides/settings': { illustration: 'settings/general', level: 'comfortable' },
  'guides/settings/ai-and-models': { illustration: 'settings/ai_models', level: 'comfortable' },
  'guides/settings/credentials': { illustration: 'settings/privacy_data', level: 'comfortable' },
  'guides/settings/embeddings': { illustration: 'settings/embeddings', level: 'expert' },
  'guides/settings/images': { illustration: 'empty/image_ideas', level: 'comfortable' },
  'guides/settings/import': { illustration: 'settings/import', level: 'comfortable' },
  'guides/settings/learning': { illustration: 'settings/learning', level: 'comfortable' },
  'guides/settings/notifications': { illustration: 'settings/notifications', level: 'beginner' },
  'guides/settings/privacy-and-data': { illustration: 'settings/privacy_data', level: 'comfortable' },
  'guides/settings/reading-writing': { illustration: 'settings/reading_writing', level: 'comfortable' },
  'guides/settings/shortcuts-and-advanced': { illustration: 'settings/shortcuts', level: 'expert' },
  'guides/data': { illustration: 'settings/privacy_data', level: 'comfortable' },

  reference: { illustration: 'guide/read' },
  'reference/keyboard-shortcuts': { illustration: 'settings/shortcuts' },
  'reference/commands': { illustration: 'settings/shortcuts' },
  'reference/post-syntax': { illustration: 'spot/writing' },
  'reference/settings': { illustration: 'settings/general' },
  'reference/import-formats': { illustration: 'settings/import' },
  'reference/data-and-files': { illustration: 'settings/privacy_data' },
  'reference/glossary': { illustration: 'spot/reading' },
  'reference/troubleshooting': { illustration: 'notice/error' },
};

/** The section a page belongs to, from its path (`['guides', 'vault', 'import']`). */
export function sectionOf(slugs: string[]): Section {
  for (let length = slugs.length; length > 0; length--) {
    const section = sections[slugs.slice(0, length).join('/')];
    if (section) return section;
  }
  return home;
}
