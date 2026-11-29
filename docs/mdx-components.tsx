import defaultMdxComponents from 'fumadocs-ui/mdx';
import { Step, Steps } from 'fumadocs-ui/components/steps';
import { Tab, Tabs } from 'fumadocs-ui/components/tabs';
import { Accordion, Accordions } from 'fumadocs-ui/components/accordion';
import { File, Files, Folder } from 'fumadocs-ui/components/files';
import type { MDXComponents } from 'mdx/types';
import { Download, DownloadBand, DownloadTable } from '@/components/download';
import { FeatureCard, FeatureCards } from '@/components/feature-card';
import { Hero } from '@/components/hero';
import { IllustrationFigure } from '@/components/illustration';
import { Kbd, Shortcut } from '@/components/kbd';
import { LevelBadge } from '@/components/level-badge';
import { NextStep, NextSteps } from '@/components/next-steps';
import { Reveal } from '@/components/reveal';
import { Screenshot, ScreenshotGrid } from '@/components/screenshot';
import { TableScroll } from '@/components/table-scroll';
import { UiLabel } from '@/components/ui-label';

export function getMDXComponents(components?: MDXComponents): MDXComponents {
  return {
    ...defaultMdxComponents,
    table: TableScroll,
    Step,
    Steps,
    Tab,
    Tabs,
    Accordion,
    Accordions,
    File,
    Files,
    Folder,
    Screenshot,
    ScreenshotGrid,
    Kbd,
    Shortcut,
    UiLabel,
    Hero,
    Download,
    DownloadBand,
    DownloadTable,
    Illustration: IllustrationFigure,
    LevelBadge,
    Reveal,
    FeatureCard,
    FeatureCards,
    NextStep,
    NextSteps,
    ...components,
  };
}

export const useMDXComponents = getMDXComponents;
