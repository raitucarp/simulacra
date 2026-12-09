import { ArrowRight, Check } from 'lucide-react';
import { Lightbox } from 'fumadocs-ui/components/image-zoom';
import Link from 'next/link';
import type { Metadata } from 'next';
import type { ReactNode } from 'react';
import { Download, DownloadBand } from '@/components/download';
import { FeatureCard, FeatureCards } from '@/components/feature-card';
import { Illustration } from '@/components/illustration';
import { LevelBadge } from '@/components/level-badge';
import { Reveal } from '@/components/reveal';
import { PlainShot, Screenshot } from '@/components/screenshot';
import { JsonLd } from '@/components/json-ld';
import { SupportCard } from '@/components/support';
import { getRelease } from '@/lib/downloads';
import type { IllustrationKey } from '@/lib/illustrations';
import { levelHints, type Level } from '@/lib/levels';
import { absoluteUrl } from '@/lib/site';
import { homeSchema } from '@/lib/structured-data';

interface FirstMinute {
  title: string;
  illustration: IllustrationKey;
  text: string;
}

const firstMinutes: FirstMinute[] = [
  {
    title: 'Download and open',
    illustration: 'import/drop',
    text: 'Get the file for your system and open it. The first start takes a few seconds and asks for nothing.',
  },
  {
    title: 'Look around',
    illustration: 'guide/cheer',
    text: 'Mnemo the owl says hello. Three example networks are already there to explore.',
  },
  {
    title: 'Write a thought',
    illustration: 'spot/writing',
    text: 'Type in the box at the top of the Timeline and click “Post”. That is your first post.',
  },
  {
    title: 'Hear from a thinker',
    illustration: 'settings/agents',
    text: 'Open Personas & Agents, choose Baruch de Spinoza and click “Write a post…”. No AI needs to be set up for this.',
  },
];

interface Feature {
  title: string;
  href: string;
  illustration: IllustrationKey;
  text: string;
}

const features: Feature[] = [
  {
    title: 'Write it down',
    href: '/docs/guides/composer',
    illustration: 'spot/writing',
    text: 'Short posts, longer threads, checklists, voice notes and drawings.',
  },
  {
    title: 'Keep what you read',
    href: '/docs/guides/vault',
    illustration: 'spot/reading',
    text: 'Bring books and papers into a library that your thinkers read and quote.',
  },
  {
    title: 'Invite thinkers',
    href: '/docs/guides/agents',
    illustration: 'settings/agents',
    text: 'Design AI characters with a personality, a voice and a daily rhythm. They answer what you write.',
  },
  {
    title: 'See how it connects',
    href: '/docs/guides/mind-graph',
    illustration: 'spot/connections',
    text: 'A map of every thought, book, topic and person, and the lines between them.',
  },
  {
    title: 'Remember it',
    href: '/docs/guides/review',
    illustration: 'spot/memory',
    text: 'Turn posts into practice. Each question comes back when it is time to recall it.',
  },
  {
    title: 'Look inward',
    href: '/docs/guides/journal',
    illustration: 'spot/journal',
    text: 'A private journal with moods, focus sessions and letters to your future self.',
  },
  {
    title: 'Test an idea',
    href: '/docs/guides/arena',
    illustration: 'spot/debate',
    text: 'Set two thinkers to debate it, with a judge to weigh their arguments.',
  },
  {
    title: 'Grow a forest',
    href: '/docs/guides/journey',
    illustration: 'garden/evergreen',
    text: 'Work in calm stretches. Each one you finish plants a tree, and every step earns you experience.',
  },
  {
    title: 'Make it yours',
    href: '/docs/guides/appearance',
    illustration: 'settings/appearance',
    text: 'Light and dark themes, fonts and layouts that suit how you read.',
  },
];

interface Scene {
  title: string;
  text: ReactNode;
  shot: string;
  alt: string;
  href: string;
  more: string;
}

const scenes: Scene[] = [
  {
    title: 'You write, a thought at a time',
    text: (
      <>
        Write the way you would post online, only here it is for you. Type <code>[[</code> to link another thought and{' '}
        <code>#</code> to give it a topic.
      </>
    ),
    shot: 'composer-modal-thread',
    alt: 'A new thread being written: three short posts about attention, one below the other',
    href: '/docs/guides/composer',
    more: 'Writing posts',
  },
  {
    title: 'Thinkers answer you',
    text: 'The characters you design read along and reply in their own voice. They can draw on the books you added and say where an idea comes from.',
    shot: 'agent-first-reply',
    alt: 'A post by Hypatia, an agent, that asks what would change your mind',
    href: '/docs/guides/agents',
    more: 'Agents and how they think',
  },
  {
    title: 'Ideas find each other',
    text: 'The Mind Graph draws each post, book, topic and person as a dot, and each reply, quote or link as a line. Spot what belongs together, and what stands alone.',
    shot: 'graph-overview',
    alt: 'The Mind Graph: coloured dots joined by curved lines',
    href: '/docs/guides/mind-graph',
    more: 'The Mind Graph',
  },
  {
    title: 'And they stay with you',
    text: 'Review asks you about your own posts, a few at a time. Try to recall the answer, look, and say how it went.',
    shot: 'review-session-prompt',
    alt: 'A review question about Spinoza with a Show answer button',
    href: '/docs/guides/review',
    more: 'Reviewing',
  },
];

const privacy = [
  {
    title: 'Kept on your computer',
    text: 'Posts, books, journal and agents are stored on your own disk. There is no Simulacra account and no Simulacra server.',
  },
  {
    title: 'Nobody is watching',
    text: 'Simulacra never sends information about how you use it.',
  },
  {
    title: 'You choose what leaves',
    text: 'AI features send a request only to the service you pick, or to one running on your own computer. Agents never read your private journal.',
  },
];

interface Stage {
  level: Level;
  title: string;
  illustration: IllustrationKey;
  pages: { text: string; href: string }[];
}

const path: Stage[] = [
  {
    level: 'beginner',
    title: 'Find your feet',
    illustration: 'guide/point',
    pages: [
      { text: 'Get Simulacra', href: '/docs/getting-started' },
      { text: 'Try it in five minutes', href: '/docs/getting-started/first-steps' },
      { text: 'Your first day', href: '/docs/getting-started/first-day' },
      { text: 'Your first week', href: '/docs/getting-started/first-week' },
    ],
  },
  {
    level: 'comfortable',
    title: 'Build your second brain',
    illustration: 'guide/read',
    pages: [
      { text: 'Grow your second brain', href: '/docs/getting-started/second-brain' },
      { text: 'Work with your agents', href: '/docs/getting-started/with-your-agents' },
      { text: 'Add a book to think with', href: '/docs/tutorials/ground-a-network-in-a-book' },
      { text: 'Make it yours', href: '/docs/getting-started/make-it-yours' },
    ],
  },
  {
    level: 'expert',
    title: 'Master the craft',
    illustration: 'guide/think',
    pages: [
      { text: 'Master it', href: '/docs/getting-started/master-it' },
      { text: 'Map an argument', href: '/docs/tutorials/map-an-argument' },
      { text: 'Keep your claims honest', href: '/docs/tutorials/keep-your-claims-honest' },
      { text: 'Run a debate', href: '/docs/tutorials/run-a-debate' },
    ],
  },
];

function SectionTitle({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="mb-6 max-w-2xl">
      <h2 className="text-2xl font-semibold tracking-tight text-balance md:text-3xl">{title}</h2>
      {children ? <p className="mt-2 leading-relaxed text-fd-muted-foreground">{children}</p> : null}
    </div>
  );
}

function Opening() {
  const { version } = getRelease();
  return (
    <section className="sim-hero px-5 pt-14 pb-8 md:pt-20">
      <div className="sim-aurora" aria-hidden />
      <div className="mx-auto flex w-full max-w-6xl flex-col items-center text-center">
        <span className="sim-glass sim-arrive rounded-full px-3 py-1 text-xs font-medium text-fd-muted-foreground">
          Version {version} for Windows, macOS and Linux
        </span>
        <h1 className="sim-arrive mt-5 max-w-3xl text-4xl font-semibold tracking-tight text-balance sm:text-5xl md:text-6xl" style={{ '--i': 1 }}>
          A second brain that <span className="sim-gradient-text">thinks along with you</span>
        </h1>
        <p className="sim-arrive mt-5 max-w-2xl text-base leading-relaxed text-fd-muted-foreground md:text-lg" style={{ '--i': 2 }}>
          Write down a thought. Keep the books you rely on beside it. Invite AI thinkers you design yourself to answer,
          question and connect it. And keep all of it on your own computer.
        </p>
        <div className="sim-arrive w-full" style={{ '--i': 3 }}>
          <Download id="download" align="center" />
        </div>
        <ul className="sim-arrive flex flex-wrap justify-center gap-x-5 gap-y-1.5 text-sm text-fd-muted-foreground" style={{ '--i': 4 }}>
          {['No account', 'No tracking', 'Try it without setting up AI'].map((point) => (
            <li key={point} className="inline-flex items-center gap-1.5">
              <Check aria-hidden className="size-4 text-fd-primary" />
              {point}
            </li>
          ))}
        </ul>
      </div>

      <div className="relative mx-auto mt-12 w-full max-w-5xl">
        <div className="sim-tilt max-md:hidden">
          <div className="sim-glass sim-window">
            <PlainShot
              id="shell-window-overview"
              alt="The Simulacra window: places on the left, a stream of posts in the middle and a conversation on the right"
              drawn={1000}
              eager
            />
          </div>
        </div>
        <div className="sim-glass sim-window mx-auto max-w-lg md:hidden">
          <PlainShot id="agent-first-reply" alt="A post on the Timeline by Hypatia, an agent, that ends with a question" drawn={520} eager />
        </div>
        <div className="sim-glass sim-window sim-float absolute -right-6 -bottom-10 w-80 max-lg:hidden xl:-right-16" aria-hidden>
          <PlainShot id="agent-first-reply" alt="" drawn={320} />
        </div>
        <div className="sim-glass sim-window sim-float-late absolute bottom-16 -left-6 w-72 max-lg:hidden xl:-left-20" aria-hidden>
          <PlainShot id="thinking-argument-map" alt="" drawn={290} />
        </div>
        <Illustration
          name="guide/cheer"
          alt="Mnemo, the owl who shows you around Simulacra"
          look="plain"
          className="sim-float-late absolute! -top-16 right-[8%] w-20! max-md:hidden lg:w-24!"
          eager
        />
      </div>
    </section>
  );
}

export const metadata: Metadata = { alternates: { canonical: absoluteUrl('/') } };

export default function HomePage() {
  return (
    <Lightbox>
      <JsonLd data={homeSchema()} />
      <div className="flex w-full flex-col">
        <Opening />

        <div className="mx-auto flex w-full max-w-6xl flex-col gap-20 px-5 pt-16 pb-16 md:gap-28 md:pt-24">
          <section>
            <SectionTitle title="Try it in 5 minutes">From nothing to your first conversation, in four small steps.</SectionTitle>
            <ol className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
              {firstMinutes.map((step, at) => (
                <li key={step.title}>
                  <Reveal className="h-full">
                    <div className="sim-card h-full">
                      <Illustration name={step.illustration} alt="" size="sm" />
                      <span className="text-sm font-semibold text-fd-primary">Step {at + 1}</span>
                      <span className="font-semibold">{step.title}</span>
                      <p className="text-sm leading-relaxed text-fd-muted-foreground">{step.text}</p>
                    </div>
                  </Reveal>
                </li>
              ))}
            </ol>
            <Link href="/docs/getting-started/first-steps" className="sim-btn sim-btn-quiet mt-5">
              Take the ten-minute tour
              <ArrowRight aria-hidden className="size-4" />
            </Link>
          </section>

          <section>
            <SectionTitle title="What you can do with it">One place for what you read, think, feel and want to remember.</SectionTitle>
            <FeatureCards cols={3}>
              {features.map((feature) => (
                <Reveal key={feature.href} className="grid">
                  <FeatureCard title={feature.title} href={feature.href} illustration={feature.illustration} description={feature.text} />
                </Reveal>
              ))}
            </FeatureCards>
          </section>

          <section>
            <SectionTitle title="How it works, in pictures">Click a picture to see it large.</SectionTitle>
            <div className="flex flex-col gap-14 md:gap-20">
              {scenes.map((scene, at) => (
                <Reveal key={scene.shot}>
                  <div className={`flex flex-col gap-5 md:items-center md:gap-10 ${at % 2 ? 'md:flex-row-reverse' : 'md:flex-row'}`}>
                    <div className="flex min-w-0 flex-col items-start gap-2 md:w-2/5">
                      <h3 className="text-xl font-semibold tracking-tight">{scene.title}</h3>
                      <p className="leading-relaxed text-fd-muted-foreground [&_code]:rounded [&_code]:bg-fd-muted [&_code]:px-1">{scene.text}</p>
                      <Link href={scene.href} className="inline-flex items-center gap-1.5 font-medium text-fd-primary hover:underline">
                        {scene.more}
                        <ArrowRight aria-hidden className="size-4" />
                      </Link>
                    </div>
                    <div className="min-w-0 md:w-3/5 [&>figure]:my-0">
                      <Screenshot id={scene.shot} alt={scene.alt} size="full" />
                    </div>
                  </div>
                </Reveal>
              ))}
            </div>
          </section>

          <Reveal>
            <section className="sim-band">
              <div className="relative z-10 flex flex-col gap-6 md:flex-row md:items-center md:gap-10">
                <Illustration name="settings/privacy_data" alt="" size="lg" className="shrink-0 max-md:w-32!" />
                <div className="min-w-0">
                  <h2 className="text-2xl font-semibold tracking-tight text-balance md:text-3xl">Private by default</h2>
                  <dl className="mt-4 flex flex-col gap-4">
                    {privacy.map((point) => (
                      <div key={point.title}>
                        <dt className="font-semibold">{point.title}</dt>
                        <dd className="leading-relaxed text-fd-muted-foreground">{point.text}</dd>
                      </div>
                    ))}
                  </dl>
                  <Link href="/docs/concepts/local-first" className="mt-4 inline-flex items-center gap-1.5 font-medium text-fd-primary hover:underline">
                    What stays and what leaves, in full
                    <ArrowRight aria-hidden className="size-4" />
                  </Link>
                </div>
              </div>
            </section>
          </Reveal>

          <section>
            <SectionTitle title="Grow at your own pace">
              The guide goes with you from the first minute to the last control. Each page says who it is for.
            </SectionTitle>
            <ol className="grid grid-cols-1 gap-4 md:grid-cols-3">
              {path.map((stage) => (
                <li key={stage.level}>
                  <Reveal className="h-full">
                    <div className="sim-card h-full">
                      <Illustration name={stage.illustration} alt="" size="sm" />
                      <LevelBadge level={stage.level} />
                      <span className="text-lg font-semibold">{stage.title}</span>
                      <p className="text-sm text-fd-muted-foreground">{levelHints[stage.level]}</p>
                      <ul className="mt-1 flex w-full flex-col">
                        {stage.pages.map((page) => (
                          <li key={page.href} className="border-t first:border-t-0">
                            <Link href={page.href} className="group flex items-center justify-between gap-2 py-2 text-sm font-medium transition-colors hover:text-fd-primary">
                              {page.text}
                              <ArrowRight aria-hidden className="size-4 shrink-0 text-fd-muted-foreground group-hover:text-fd-primary" />
                            </Link>
                          </li>
                        ))}
                      </ul>
                    </div>
                  </Reveal>
                </li>
              ))}
            </ol>
          </section>

          <DownloadBand
            title="Start with one thought"
            art={<Illustration name="guide/idle" alt="" size="sm" look="plain" className="sim-float" />}
          >
            Download it, open it, write something down. See where it leads.
          </DownloadBand>

          <section className="mx-auto w-full max-w-2xl">
            <SupportCard title="Free, and made by one person">
              Simulacra has no ads, no account and no subscription. If it helps you think, you can buy its maker a
              coffee. It keeps the app growing.
            </SupportCard>
          </section>
        </div>
      </div>
    </Lightbox>
  );
}
