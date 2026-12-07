//! The Lucide icons [`LucideIcon`](crate::ui::icons::LucideIcon) maps to, embedded one by one
//! instead of the kit's full ~1 MiB catalog. Add the kit variant here when the catalog grows;
//! `ui::assets::tests` fails for any catalog path this set (or the kit defaults) cannot serve.

gpui_kit::assets::icon_assets!(
    pub CatalogIcons,
    [
        Activity, Archive, ArrowDown, ArrowLeft, ArrowRight, ArrowUp, BookOpen, Bot, Boxes, Brain,
        Calendar, Check, ChevronDown, ChevronLeft, ChevronRight, ChevronUp, ChevronsUpDown,
        CircleQuestionMark, Clock, Compass, Copy, Cpu, Dices, Ellipsis, ExternalLink, Eye, FileText,
        Folder, Funnel, GitBranch, Globe, Hash, Heart, Image, Info, Keyboard, Library, Link2, Lock, Maximize2,
        MessageSquare, Minimize2, Minus, Moon, Palette, PanelLeft, PanelRight, Pin, Plus, RefreshCw,
        Repeat, Search, Send, Settings, Share2, SlidersHorizontal, Sparkles, SquarePen, Sun, SunMoon, Tag,
        Terminal, Trash, User, UserCheck, Users, Volume2, Wifi, X, Zap,
        // sb A2
        Command, CornerDownLeft, FileUp, MessageSquarePlus, PanelLeftClose, PanelLeftOpen, PinOff, Star,
        StickyNote, UserPlus,
        // sb B1
        LayoutGrid, List, Bookmark, Quote, ArrowUpDown, BookMarked, Languages, MapPin,
        // sb B2
        Feather, Pilcrow, VenetianMask,
        // sb C2
        Network, Shield, Scale, Puzzle, Swords, Gauge, GitCompareArrows, FlaskConical, ListTree, ChevronsDownUp,
        // sb C3
        ImagePlus,
        // sb C1
        GraduationCap, Layers, ListOrdered, ChartColumn, Flame, Target, Lightbulb, RotateCcw, WandSparkles,
        TextCursorInput, Trophy, Pause, Play,
        // sb C1b
        MessageSquareReply, CircleStop, Eraser, ArrowLeftRight, ListChecks,
        // sb E3
        NotebookPen, HeartPulse, Timer, Mail, MailOpen, LockOpen, Shuffle, Paperclip, HandHeart,
        // sb E1
        Waypoints, Atom, Percent, ChartScatter, Split, CalendarClock, GripVertical,
        // sb F1
        Save, Bold, Italic, Underline, Code,
        // sb F2
        Pencil, RotateCcwClock, BookmarkCheck, FolderPlus, Download, KeyRound, ShieldCheck, ArchiveRestore, Package, LockKeyhole, FileDiff,
        // epic R
        FaceSlightlySmilingPlus,
        // epic W
        NotebookText, CalendarDays, CalendarRange, SquareKanban,
        // N3: the garden; N11: voice notes; N12: drawings
        Sprout, Flower2, TreePine, Mic, PenTool,
        // M1: the title bar app menu
        Menu,
        // WS6: icons of the docs pages
        Anchor, AppWindow, Bell, BookA, BookOpenText, ClipboardCheck, Database, FileInput, FolderTree, Footprints, Hammer, HardDrive, HeartHandshake, Hourglass, IdCard,
        Landmark, LifeBuoy, Megaphone, MessageSquareQuote, MessagesSquare, Paintbrush, PenLine, PencilRuler, Rocket, Shapes, SquareTerminal, Sunrise, SwatchBook, Type, UsersRound, Wand, Images, Map, Mountain, Rows3, Trees,
        // alchemy: its families and nodes
        ClipboardPaste, Sigma, WholeWord, TextQuote, Brackets, Speech, Combine, GitMerge, Blend, ArrowDownAZ, CopyMinus, Dice5, Route, Telescope, SearchCode, Microscope,
        Milestone, Drama, Theater, Highlighter, Orbit, MessageCircleReply, FlaskRound, Reply, ListPlus, FolderInput, TestTubeDiagonal, Merge, Glasses, Scroll, ArrowDownWideNarrow, Spline,
    ]
);
