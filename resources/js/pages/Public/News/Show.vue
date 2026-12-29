<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { Head, Link, useForm } from '@inertiajs/vue3';
import PublicLayout from '@/layouts/PublicLayout.vue';
import { notify } from '@/lib/toast';
import {
    Home,
    ChevronRight,
    Calendar,
    Eye,
    Clock,
    Share2,
    Link2,
    Check,
    ZoomIn,
    ZoomOut,
    X,
    MessageSquare,
    Reply,
    RefreshCw,
    KeyRound,
    Send,
    Loader2,
    TrendingUp,
    BookOpen,
    Quote,
    Lock,
} from 'lucide-vue-next';

interface ArticleDetail {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    content: string;
    featured_image: string | null;
    meta_description: string;
    views_count: number;
    allow_comments: boolean;
    published_at: string;
    updated_at: string;
    category_code: string;
    category_name: string;
    category_slug: string;
}

interface NewsSummary {
    id: string;
    title: string;
    slug: string;
    excerpt: string;
    featured_image: string | null;
    category_code: string;
    category_name: string;
    category_slug: string;
    published_at: string;
    views_count: number;
}

interface FlatComment {
    id: string;
    parent_id: string | null;
    author_name: string;
    body: string;
    created_at: string;
}

interface CommentNode extends FlatComment {
    replies: CommentNode[];
}

interface CaptchaPayload {
    image: string;
    token: string;
    expires_in: number;
}

interface Props {
    article: ArticleDetail;
    relatedNews: NewsSummary[];
    trendingNews: NewsSummary[];
    comments: FlatComment[];
    captcha: CaptchaPayload;
}

const props = defineProps<Props>();

// Reading time estimate
const readingMinutes = computed(() => {
    const words = props.article.content.trim().split(/\s+/).length;
    return Math.max(1, Math.ceil(words / 200));
});

// Format Indonesian date
const formatDate = (iso: string): string => {
    try {
        return new Intl.DateTimeFormat('id-ID', {
            timeZone: 'Asia/Jakarta',
            day: '2-digit',
            month: 'long',
            year: 'numeric',
        }).format(new Date(iso));
    } catch {
        return iso;
    }
};

const formatDateTime = (iso: string): string => {
    try {
        return (
            new Intl.DateTimeFormat('id-ID', {
                timeZone: 'Asia/Jakarta',
                day: '2-digit',
                month: 'short',
                year: 'numeric',
                hour: '2-digit',
                minute: '2-digit',
            }).format(new Date(iso)) + ' WIB'
        );
    } catch {
        return iso;
    }
};

const isRichHtmlContent = computed(() => /<[a-z][\s\S]*>/i.test(props.article.content || ''));

// Parse content into paragraphs and editorial blockquotes
interface ContentBlock {
    type: 'paragraph' | 'quote';
    text: string;
    attribution?: string;
}

const contentBlocks = computed<ContentBlock[]>(() => {
    const rawLines = props.article.content
        .split(/\n+/)
        .map((line) => line.trim())
        .filter(Boolean);

    return rawLines.map((line) => {
        if (line.startsWith('>')) {
            const cleaned = line.replace(/^>+\s*/, '').trim();
            const parts = cleaned.split(/\s+—\s+|\s+--\s+/);
            return {
                type: 'quote',
                text: parts[0].replace(/^[""]|[""]$/g, '').trim(),
                attribution: parts[1]?.trim(),
            };
        }
        // Detect natural direct quotes starting with " or “
        if ((line.startsWith('"') || line.startsWith('“')) && line.length > 25) {
            const parts = line.split(/\s+—\s+|\s+--\s+/);
            return {
                type: 'quote',
                text: parts[0].replace(/^[""“”]|[""“”]$/g, '').trim(),
                attribution: parts[1]?.trim(),
            };
        }
        return { type: 'paragraph', text: line };
    });
});

// Soft Lightweight Image Lightbox (Mendukung Foto Sampul & Gambar Sisipan Artikel)
const isLightboxOpen = ref(false);
const isZoomed = ref(false);
const lightboxSrc = ref('');
const lightboxCaption = ref('');

const openLightbox = (src?: string, caption?: string) => {
    const resolvedSrc = src || props.article.featured_image || '';
    if (!resolvedSrc) return;
    lightboxSrc.value = resolvedSrc;
    lightboxCaption.value =
        caption ||
        `Dokumentasi ${props.article.category_name} — BAPPERIDA Kabupaten Pringsewu`;
    isLightboxOpen.value = true;
    isZoomed.value = false;
    document.body.style.overflow = 'hidden';
};

const handleArticleContentClick = (event: MouseEvent) => {
    const target = event.target as HTMLElement | null;
    if (!target || target.tagName !== 'IMG') return;
    const img = target as HTMLImageElement;
    const figure = img.closest('figure');
    const captionText = figure?.querySelector('figcaption')?.textContent?.trim() || img.alt || '';
    openLightbox(img.src, captionText);
};

const closeLightbox = () => {
    isLightboxOpen.value = false;
    isZoomed.value = false;
    document.body.style.overflow = '';
};

const handleKeydown = (e: KeyboardEvent) => {
    if (e.key === 'Escape' && isLightboxOpen.value) {
        closeLightbox();
    }
};

// Share URLs & Copy Link (termasuk judul, cuplikan konten & tautan kanonik)
const currentUrl = ref(typeof window !== 'undefined' ? window.location.href : '');
const copied = ref(false);

const sharePayload = computed(() => {
    const rawUrl =
        currentUrl.value ||
        (typeof window !== 'undefined' ? window.location.href : `https://bapperida.pringsewukab.go.id/berita/${props.article.slug}`);
    const title = props.article.title || '';
    const excerpt = (props.article.excerpt || props.article.meta_description || '').trim();
    const shortExcerpt = excerpt.length > 180 ? `${excerpt.slice(0, 177).trim()}...` : excerpt;

    const waMessage = shortExcerpt
        ? `*${title}*\n\n${shortExcerpt}\n\nBaca selengkapnya:\n${rawUrl}`
        : `*${title}*\n\nBaca selengkapnya:\n${rawUrl}`;

    const shortText = shortExcerpt ? `${title} — ${shortExcerpt}` : `${title} — BAPPERIDA Kabupaten Pringsewu`;

    return {
        url: rawUrl,
        whatsapp: `https://api.whatsapp.com/send?text=${encodeURIComponent(waMessage)}`,
        facebook: `https://www.facebook.com/sharer/sharer.php?u=${encodeURIComponent(rawUrl)}&quote=${encodeURIComponent(shortText)}`,
        twitter: `https://twitter.com/intent/tweet?text=${encodeURIComponent(shortText)}&url=${encodeURIComponent(rawUrl)}`,
        telegram: `https://t.me/share/url?url=${encodeURIComponent(rawUrl)}&text=${encodeURIComponent(shortText)}`,
    };
});

const copyLink = async () => {
    const targetUrl = sharePayload.value.url;
    try {
        if (navigator.clipboard && window.isSecureContext) {
            await navigator.clipboard.writeText(targetUrl);
        } else {
            const ta = document.createElement('textarea');
            ta.value = targetUrl;
            ta.style.position = 'fixed';
            ta.style.left = '-9999px';
            document.body.appendChild(ta);
            ta.select();
            document.execCommand('copy');
            document.body.removeChild(ta);
        }
        copied.value = true;
        notify.success('Tautan Disalin', 'URL berita telah disalin ke papan klip.');
        setTimeout(() => {
            copied.value = false;
        }, 2500);
    } catch {
        notify.error('Gagal Menyalin', 'Silakan salin tautan langsung dari address bar.');
    }
};

// Build Comment Treeview
const commentTree = computed<CommentNode[]>(() => {
    const map = new Map<string, CommentNode>();
    const roots: CommentNode[] = [];

    for (const c of props.comments) {
        map.set(c.id, { ...c, replies: [] });
    }

    for (const c of props.comments) {
        const node = map.get(c.id)!;
        if (c.parent_id && map.has(c.parent_id)) {
            map.get(c.parent_id)!.replies.push(node);
        } else {
            roots.push(node);
        }
    }

    return roots;
});

// Comment Form + Reply + CAPTCHA
const captchaImage = ref(props.captcha.image);
const isRefreshingCaptcha = ref(false);
const replyingTo = ref<{ id: string; author_name: string } | null>(null);
const commentFormEl = ref<HTMLElement | null>(null);

const form = useForm({
    author_name: '',
    author_email: '',
    body: '',
    parent_id: null as string | null,
    captcha_code: '',
    captcha_token: props.captcha.token,
    website_url: '', // Anti-bot honeypot
});

const startReply = (comment: FlatComment) => {
    replyingTo.value = { id: comment.id, author_name: comment.author_name };
    form.parent_id = comment.id;
    commentFormEl.value?.scrollIntoView({ behavior: 'smooth', block: 'center' });
};

const cancelReply = () => {
    replyingTo.value = null;
    form.parent_id = null;
};

const getCsrfToken = (): string => {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const refreshCaptcha = async (showToast = true) => {
    if (isRefreshingCaptcha.value) return;
    isRefreshingCaptcha.value = true;

    try {
        const res = await fetch('/berita/captcha/refresh', {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                'X-XSRF-TOKEN': getCsrfToken(),
            },
            credentials: 'same-origin',
        });
        if (!res.ok) throw new Error('Failed');
        const data = (await res.json()) as CaptchaPayload;
        captchaImage.value = data.image;
        form.captcha_token = data.token;
        form.captcha_code = '';
        form.clearErrors('captcha_code');
        if (showToast) {
            notify.info('CAPTCHA Diperbarui', 'Masukkan 6 karakter kode keamanan baru.');
        }
    } catch {
        notify.error('Gagal Memuat CAPTCHA', 'Silakan muat ulang halaman.');
    } finally {
        isRefreshingCaptcha.value = false;
    }
};

const handleCaptchaInput = (e: Event) => {
    const el = e.target as HTMLInputElement;
    form.captcha_code = el.value.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 6);
};

const submitComment = () => {
    if (form.processing) return;

    if (form.captcha_code.length !== 6) {
        notify.warning('CAPTCHA Belum Lengkap', 'Masukkan 6 karakter kode keamanan terlebih dahulu.');
        return;
    }

    form.post(`/berita/${props.article.slug}/komentar`, {
        preserveScroll: true,
        onSuccess: async () => {
            notify.success(
                'Komentar Terkirim',
                'Terima kasih! Komentar Anda akan segera tampil setelah disetujui moderator BAPPERIDA.'
            );
            form.reset('author_name', 'author_email', 'body', 'captcha_code');
            cancelReply();
            await refreshCaptcha(false);
        },
        onError: async (errors) => {
            const msg = Object.values(errors)[0] || 'Periksa kembali isian komentar Anda.';
            notify.error('Gagal Mengirim Komentar', msg);
            await refreshCaptcha(false);
        },
    });
};

const initials = (name: string): string => {
    const parts = name.trim().split(/\s+/);
    if (parts.length >= 2) return (parts[0][0] + parts[1][0]).toUpperCase();
    return name.slice(0, 2).toUpperCase();
};

onMounted(() => {
    currentUrl.value = window.location.href;
    window.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
    window.removeEventListener('keydown', handleKeydown);
    document.body.style.overflow = '';
});
</script>

<template>
    <Head>
        <title>{{ article.title }} - BAPPERIDA Kabupaten Pringsewu</title>
        <meta name="description" :content="article.meta_description" />
        <meta property="og:type" content="article" />
        <meta property="og:title" :content="article.title" />
        <meta property="og:description" :content="article.meta_description" />
        <meta
            v-if="article.featured_image"
            property="og:image"
            :content="article.featured_image"
        />
        <meta name="twitter:card" content="summary_large_image" />
        <meta name="twitter:title" :content="article.title" />
        <meta name="twitter:description" :content="article.meta_description" />
    </Head>

    <PublicLayout :title="article.title">
        <!-- Breadcrumb Bar -->
        <div class="bg-white border-b border-slate-200/80">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 py-3">
                <nav aria-label="Breadcrumb" class="flex items-center flex-wrap gap-1.5 text-xs text-slate-500">
                    <Link href="/" class="inline-flex items-center gap-1 hover:text-[#024425] font-medium transition-colors">
                        <Home class="w-3.5 h-3.5 text-[#006c3a]" />
                        <span>Beranda</span>
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <Link href="/berita" class="hover:text-[#024425] font-medium transition-colors">
                        Warta & Berita
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <Link
                        :href="`/berita/${article.category_slug}`"
                        class="font-semibold text-[#006c3a] hover:text-[#024425] hover:underline transition-colors"
                    >
                        {{ article.category_code }} • {{ article.category_name }}
                    </Link>
                    <ChevronRight class="w-3.5 h-3.5 text-slate-300 shrink-0" />
                    <span class="text-slate-800 font-bold line-clamp-1 max-w-xs sm:max-w-md" aria-current="page">
                        {{ article.title }}
                    </span>
                </nav>
            </div>
        </div>

        <!-- Main Article + Sidebar Layout -->
        <div class="bg-[#F8FAFC] py-8 sm:py-12">
            <div class="max-w-7xl mx-auto px-4 sm:px-8 grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
                <!-- MAIN ARTICLE COLUMN (8 cols) -->
                <div class="lg:col-span-8 space-y-8">
                    <article class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <!-- Article Header -->
                        <header class="p-6 sm:p-8 pb-5 space-y-4">
                            <div class="flex flex-wrap items-center gap-2">
                                <Link
                                    :href="`/berita/${article.category_slug}`"
                                    class="px-2.5 py-1 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-extrabold uppercase tracking-wider transition-colors"
                                >
                                    {{ article.category_code }}
                                </Link>
                                <Link
                                    :href="`/berita/${article.category_slug}`"
                                    class="px-2.5 py-1 rounded-xs bg-emerald-50 hover:bg-emerald-100 text-[#024425] border border-emerald-200/80 text-[11px] font-bold transition-colors"
                                >
                                    {{ article.category_name }}
                                </Link>
                            </div>

                            <h1 class="text-2xl sm:text-3xl lg:text-[32px] font-extrabold text-slate-900 tracking-tight leading-[1.28]">
                                {{ article.title }}
                            </h1>

                            <p class="text-sm sm:text-base text-slate-600 leading-relaxed font-medium border-l-3 border-[#006c3a] pl-4">
                                {{ article.excerpt }}
                            </p>

                            <!-- Meta Bar -->
                            <div class="flex flex-wrap items-center justify-between gap-3 pt-3 border-t border-slate-100 text-xs text-slate-500">
                                <div class="flex flex-wrap items-center gap-4">
                                    <span class="inline-flex items-center gap-1.5 font-medium">
                                        <Calendar class="w-3.5 h-3.5 text-[#006c3a]" />
                                        <time :datetime="article.published_at">{{ formatDate(article.published_at) }}</time>
                                    </span>
                                    <span class="inline-flex items-center gap-1.5 font-medium">
                                        <Clock class="w-3.5 h-3.5 text-[#006c3a]" />
                                        {{ readingMinutes }} menit baca
                                    </span>
                                    <span class="inline-flex items-center gap-1.5 font-medium">
                                        <Eye class="w-3.5 h-3.5 text-[#006c3a]" />
                                        {{ article.views_count }} kali dibaca
                                    </span>
                                </div>

                                <span class="text-[11px] font-semibold text-slate-400">
                                    Redaksi BAPPERIDA Pringsewu
                                </span>
                            </div>
                        </header>

                        <!-- Clickable Zoomable Featured Image -->
                        <figure v-if="article.featured_image" class="px-6 sm:px-8">
                            <button
                                type="button"
                                class="relative w-full aspect-[16/9] rounded-md overflow-hidden bg-slate-100 border border-slate-200/80 group cursor-zoom-in block"
                                @click="openLightbox()"
                            >
                                <img
                                    :src="article.featured_image"
                                    :alt="article.title"
                                    class="w-full h-full object-cover group-hover:scale-[1.02] transition-transform duration-500"
                                />
                                <span class="absolute bottom-3 right-3 inline-flex items-center gap-1.5 px-3 py-1.5 rounded-sm bg-slate-950/70 text-white text-[11px] font-semibold backdrop-blur-xs opacity-90 group-hover:opacity-100 transition-opacity">
                                    <ZoomIn class="w-3.5 h-3.5 text-emerald-300" />
                                    <span>Klik untuk perbesar</span>
                                </span>
                            </button>
                            <figcaption class="text-[11px] text-slate-400 mt-2 text-center">
                                Dokumentasi {{ article.category_name }} — BAPPERIDA Kabupaten Pringsewu
                            </figcaption>
                        </figure>

                        <!-- Article Body (Rich HTML from Editor OR Legacy Plain Text with Blockquote) -->
                        <div class="p-6 sm:p-8 space-y-5">
                            <div
                                v-if="isRichHtmlContent"
                                class="article-rich-content text-[15px] sm:text-base text-slate-700 leading-[1.9]"
                                @click="handleArticleContentClick"
                                v-html="article.content"
                            />
                            <template v-else v-for="(block, idx) in contentBlocks" :key="idx">
                                <blockquote
                                    v-if="block.type === 'quote'"
                                    class="my-6 p-5 sm:p-6 rounded-md bg-emerald-50/60 border-l-4 border-[#006c3a] relative"
                                >
                                    <Quote class="w-6 h-6 text-[#006c3a]/25 mb-2" />
                                    <p class="text-sm sm:text-base italic font-medium text-[#024425] leading-[1.8] text-justify">
                                        “{{ block.text }}”
                                    </p>
                                    <footer
                                        v-if="block.attribution"
                                        class="mt-2.5 text-xs font-bold text-[#006c3a] not-italic"
                                    >
                                        — {{ block.attribution }}
                                    </footer>
                                </blockquote>

                                <p
                                    v-else
                                    class="text-[15px] sm:text-base text-slate-700 leading-[1.9] text-justify"
                                >
                                    {{ block.text }}
                                </p>
                            </template>
                        </div>

                        <!-- Social Share & Copy Link Bar -->
                        <div class="px-6 sm:px-8 py-5 bg-slate-50/80 border-t border-slate-200/80 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                            <div class="flex items-center gap-2 text-xs font-bold text-[#024425]">
                                <Share2 class="w-4 h-4 text-[#006c3a]" />
                                <span>Bagikan Berita Ini:</span>
                            </div>

                            <div class="flex flex-wrap items-center gap-2">
                                <!-- WhatsApp Official Icon -->
                                <a
                                    :href="sharePayload.whatsapp"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    title="Bagikan ke WhatsApp"
                                    aria-label="Bagikan ke WhatsApp"
                                    class="w-9 h-9 rounded-md bg-[#25D366] hover:bg-[#1ebe5d] text-white inline-flex items-center justify-center shadow-2xs hover:-translate-y-0.5 transition-all"
                                >
                                    <svg viewBox="0 0 24 24" class="w-4.5 h-4.5 fill-current" aria-hidden="true">
                                        <path d="M20.52 3.48A11.86 11.86 0 0 0 12.06 0C5.5 0 .16 5.34.16 11.9c0 2.1.55 4.15 1.6 5.95L0 24l6.33-1.66a11.86 11.86 0 0 0 5.73 1.46h.01c6.56 0 11.9-5.34 11.9-11.9 0-3.18-1.24-6.17-3.45-8.42ZM12.07 21.8h-.01a9.87 9.87 0 0 1-5.03-1.38l-.36-.21-3.76.99 1-3.66-.24-.38a9.86 9.86 0 0 1-1.51-5.26c0-5.45 4.44-9.89 9.91-9.89 2.65 0 5.13 1.03 7 2.9a9.82 9.82 0 0 1 2.9 7c0 5.46-4.44 9.89-9.9 9.89Zm5.43-7.41c-.3-.15-1.76-.87-2.03-.97-.27-.1-.47-.15-.67.15-.2.3-.77.97-.94 1.17-.17.2-.35.22-.65.07-.3-.15-1.26-.46-2.4-1.48-.89-.79-1.48-1.76-1.66-2.06-.17-.3-.02-.46.13-.61.13-.13.3-.35.45-.52.15-.17.2-.3.3-.5.1-.2.05-.37-.02-.52-.08-.15-.67-1.62-.92-2.22-.24-.58-.49-.5-.67-.51h-.57c-.2 0-.52.07-.8.37-.27.3-1.04 1.02-1.04 2.48s1.07 2.88 1.22 3.08c.15.2 2.1 3.2 5.08 4.49.71.31 1.26.49 1.69.63.71.23 1.36.2 1.87.12.57-.09 1.76-.72 2.01-1.41.25-.7.25-1.29.17-1.41-.07-.12-.27-.2-.57-.35Z"/>
                                    </svg>
                                </a>

                                <!-- Facebook Official Icon -->
                                <a
                                    :href="sharePayload.facebook"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    title="Bagikan ke Facebook"
                                    aria-label="Bagikan ke Facebook"
                                    class="w-9 h-9 rounded-md bg-[#1877F2] hover:bg-[#1465d1] text-white inline-flex items-center justify-center shadow-2xs hover:-translate-y-0.5 transition-all"
                                >
                                    <svg viewBox="0 0 24 24" class="w-4.5 h-4.5 fill-current" aria-hidden="true">
                                        <path d="M24 12.07C24 5.41 18.63 0 12 0S0 5.4 0 12.07C0 18.1 4.39 23.1 10.13 24v-8.44H7.08v-3.49h3.04V9.41c0-3.02 1.8-4.7 4.54-4.7 1.31 0 2.68.24 2.68.24v2.97h-1.51c-1.49 0-1.95.93-1.95 1.89v2.26h3.33l-.53 3.49h-2.8V24C19.61 23.1 24 18.1 24 12.07Z"/>
                                    </svg>
                                </a>

                                <!-- X (Twitter) Official Icon -->
                                <a
                                    :href="sharePayload.twitter"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    title="Bagikan ke X"
                                    aria-label="Bagikan ke X"
                                    class="w-9 h-9 rounded-md bg-[#0F172A] hover:bg-black text-white inline-flex items-center justify-center shadow-2xs hover:-translate-y-0.5 transition-all"
                                >
                                    <svg viewBox="0 0 24 24" class="w-4 h-4 fill-current" aria-hidden="true">
                                        <path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z"/>
                                    </svg>
                                </a>

                                <!-- Telegram Official Icon -->
                                <a
                                    :href="sharePayload.telegram"
                                    target="_blank"
                                    rel="noopener noreferrer"
                                    title="Bagikan ke Telegram"
                                    aria-label="Bagikan ke Telegram"
                                    class="w-9 h-9 rounded-md bg-[#26A5E4] hover:bg-[#1e93ce] text-white inline-flex items-center justify-center shadow-2xs hover:-translate-y-0.5 transition-all"
                                >
                                    <svg viewBox="0 0 24 24" class="w-4.5 h-4.5 fill-current" aria-hidden="true">
                                        <path d="M11.944 0A12 12 0 0 0 0 12a12 12 0 0 0 12 12 12 12 0 0 0 12-12A12 12 0 0 0 12 0a12 12 0 0 0-.056 0zm4.962 7.224c.1-.002.321.023.465.14a.506.506 0 0 1 .171.325c.016.093.036.306.02.472-.18 1.898-.962 6.502-1.36 8.627-.168.9-.499 1.201-.82 1.23-.696.065-1.225-.46-1.9-.902-1.056-.693-1.653-1.124-2.678-1.8-1.185-.78-.417-1.21.258-1.91.177-.184 3.247-2.977 3.307-3.23.007-.032.014-.15-.056-.212s-.174-.041-.249-.024c-.106.024-1.793 1.14-5.061 3.345-.48.33-.913.49-1.302.48-.428-.008-1.252-.241-1.865-.44-.752-.245-1.349-.374-1.297-.789.027-.216.325-.437.893-.663 3.498-1.524 5.83-2.529 6.998-3.014 3.332-1.386 4.025-1.627 4.476-1.635z"/>
                                    </svg>
                                </a>

                                <!-- Salin Link (tetap memiliki ikon + teks) -->
                                <button
                                    type="button"
                                    class="inline-flex items-center gap-1.5 h-9 px-3.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold shadow-2xs transition-colors cursor-pointer"
                                    @click="copyLink"
                                >
                                    <Check v-if="copied" class="w-3.5 h-3.5 text-emerald-300" />
                                    <Link2 v-else class="w-3.5 h-3.5" />
                                    <span>{{ copied ? 'Tersalin' : 'Salin Link' }}</span>
                                </button>
                            </div>
                        </div>
                    </article>

                    <!-- COMMENTS TREEVIEW SECTION -->
                    <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-6 sm:p-8 space-y-6">
                        <div class="flex items-center justify-between border-b border-slate-100 pb-4">
                            <div class="flex items-center gap-2.5">
                                <MessageSquare class="w-5 h-5 text-[#006c3a]" />
                                <h2 class="text-lg font-extrabold text-[#024425]">
                                    Diskusi & Komentar Pembaca ({{ comments.length }})
                                </h2>
                            </div>
                            <span v-if="article.allow_comments" class="text-[11px] font-medium text-slate-400">
                                Dimoderasi oleh Admin
                            </span>
                        </div>

                        <!-- Disabled Comments Notice -->
                        <div
                            v-if="!article.allow_comments"
                            class="p-5 rounded-md bg-slate-50 border border-slate-200 flex items-center gap-3 text-xs text-slate-600"
                        >
                            <Lock class="w-4 h-4 text-slate-400 shrink-0" />
                            <span>Kolom komentar dinonaktifkan oleh redaksi untuk artikel ini.</span>
                        </div>

                        <template v-else>
                            <!-- Approved Comments Treeview -->
                            <div v-if="commentTree.length > 0" class="space-y-5">
                                <div v-for="comment in commentTree" :key="comment.id" class="space-y-3">
                                    <!-- Root Comment -->
                                    <div class="p-4 rounded-md bg-slate-50/70 border border-slate-200/80 space-y-2.5">
                                        <div class="flex items-start justify-between gap-3">
                                            <div class="flex items-center gap-2.5">
                                                <span class="w-8 h-8 rounded-full bg-[#024425] text-white text-[11px] font-extrabold flex items-center justify-center shrink-0">
                                                    {{ initials(comment.author_name) }}
                                                </span>
                                                <div>
                                                    <span class="block text-xs font-bold text-slate-900">
                                                        {{ comment.author_name }}
                                                    </span>
                                                    <span class="block text-[10px] text-slate-400">
                                                        {{ formatDateTime(comment.created_at) }}
                                                    </span>
                                                </div>
                                            </div>
                                            <button
                                                type="button"
                                                class="inline-flex items-center gap-1 px-2.5 py-1 rounded-sm text-[11px] font-bold text-[#006c3a] hover:bg-emerald-50 transition-colors cursor-pointer"
                                                @click="startReply(comment)"
                                            >
                                                <Reply class="w-3 h-3" />
                                                <span>Balas</span>
                                            </button>
                                        </div>

                                        <p class="text-xs sm:text-sm text-slate-700 leading-relaxed pl-10 text-justify">
                                            {{ comment.body }}
                                        </p>
                                    </div>

                                    <!-- Nested Replies (Treeview Branch) -->
                                    <div
                                        v-if="comment.replies.length > 0"
                                        class="ml-5 sm:ml-8 pl-4 border-l-2 border-[#006c3a]/30 space-y-3"
                                    >
                                        <div
                                            v-for="reply in comment.replies"
                                            :key="reply.id"
                                            class="p-3.5 rounded-md bg-emerald-50/40 border border-emerald-200/60 space-y-2"
                                        >
                                            <div class="flex items-start justify-between gap-2">
                                                <div class="flex items-center gap-2">
                                                    <span class="w-7 h-7 rounded-full bg-[#006c3a] text-white text-[10px] font-extrabold flex items-center justify-center shrink-0">
                                                        {{ initials(reply.author_name) }}
                                                    </span>
                                                    <div>
                                                        <span class="block text-xs font-bold text-[#024425]">
                                                            {{ reply.author_name }}
                                                        </span>
                                                        <span class="block text-[10px] text-slate-400">
                                                            {{ formatDateTime(reply.created_at) }}
                                                        </span>
                                                    </div>
                                                </div>
                                                <button
                                                    type="button"
                                                    class="inline-flex items-center gap-1 px-2 py-1 rounded-sm text-[11px] font-bold text-[#006c3a] hover:bg-white transition-colors cursor-pointer"
                                                    @click="startReply(comment)"
                                                >
                                                    <Reply class="w-3 h-3" />
                                                    <span>Balas</span>
                                                </button>
                                            </div>
                                            <p class="text-xs sm:text-sm text-slate-700 leading-relaxed pl-9 text-justify">
                                                {{ reply.body }}
                                            </p>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            <div v-else class="py-6 text-center text-xs text-slate-500 bg-slate-50 rounded-md border border-slate-200/70">
                                Belum ada komentar. Jadilah yang pertama memberikan tanggapan yang konstruktif.
                            </div>

                            <!-- New Comment / Reply Form with CAPTCHA -->
                            <div ref="commentFormEl" class="pt-5 border-t border-slate-200/80 space-y-4">
                                <div class="flex items-center justify-between gap-2">
                                    <h3 class="text-sm font-extrabold text-[#024425]">
                                        {{ replyingTo ? `Balas Komentar ${replyingTo.author_name}` : 'Tulis Komentar Anda' }}
                                    </h3>
                                    <button
                                        v-if="replyingTo"
                                        type="button"
                                        class="inline-flex items-center gap-1 text-xs font-semibold text-rose-600 hover:text-rose-800 cursor-pointer"
                                        @click="cancelReply"
                                    >
                                        <X class="w-3.5 h-3.5" />
                                        <span>Batal Balas</span>
                                    </button>
                                </div>

                                <form @submit.prevent="submitComment" class="space-y-4">
                                    <!-- Anti-Bot Honeypot -->
                                    <div class="absolute -left-[9999px] w-px h-px overflow-hidden" aria-hidden="true">
                                        <input v-model="form.website_url" type="text" tabindex="-1" autocomplete="off" />
                                    </div>

                                    <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
                                        <div>
                                            <label for="comment_name" class="block text-xs font-bold text-slate-700 mb-1">
                                                Nama Lengkap <span class="text-rose-600">*</span>
                                            </label>
                                            <input
                                                id="comment_name"
                                                v-model="form.author_name"
                                                type="text"
                                                required
                                                maxlength="120"
                                                placeholder="Nama Anda"
                                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs sm:text-sm outline-none focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15"
                                            />
                                            <p v-if="form.errors.author_name" class="text-xs text-rose-600 mt-1">
                                                {{ form.errors.author_name }}
                                            </p>
                                        </div>

                                        <div>
                                            <label for="comment_email" class="block text-xs font-bold text-slate-700 mb-1">
                                                Email (Opsional, tidak dipublikasikan)
                                            </label>
                                            <input
                                                id="comment_email"
                                                v-model="form.author_email"
                                                type="email"
                                                maxlength="160"
                                                placeholder="nama@email.com"
                                                class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs sm:text-sm outline-none focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15"
                                            />
                                            <p v-if="form.errors.author_email" class="text-xs text-rose-600 mt-1">
                                                {{ form.errors.author_email }}
                                            </p>
                                        </div>
                                    </div>

                                    <div>
                                        <label for="comment_body" class="block text-xs font-bold text-slate-700 mb-1">
                                            Tanggapan / Komentar <span class="text-rose-600">*</span>
                                        </label>
                                        <textarea
                                            id="comment_body"
                                            v-model="form.body"
                                            rows="4"
                                            required
                                            maxlength="2000"
                                            placeholder="Tuliskan tanggapan yang santun dan konstruktif..."
                                            class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs sm:text-sm leading-relaxed outline-none focus:border-[#006c3a] focus:ring-2 focus:ring-[#006c3a]/15"
                                        />
                                        <p v-if="form.errors.body" class="text-xs text-rose-600 mt-1">
                                            {{ form.errors.body }}
                                        </p>
                                    </div>

                                    <!-- CAPTCHA Block -->
                                    <div class="p-4 rounded-md bg-slate-50 border border-slate-200 space-y-2.5">
                                        <div class="flex items-center justify-between">
                                            <label for="comment_captcha" class="text-xs font-bold text-slate-700">
                                                Verifikasi Keamanan (CAPTCHA) <span class="text-rose-600">*</span>
                                            </label>
                                            <button
                                                type="button"
                                                :disabled="isRefreshingCaptcha"
                                                class="inline-flex items-center gap-1 text-[11px] font-bold text-[#006c3a] hover:text-[#024425] cursor-pointer disabled:opacity-50"
                                                @click="refreshCaptcha(true)"
                                            >
                                                <RefreshCw :class="['w-3.5 h-3.5', isRefreshingCaptcha ? 'animate-spin' : '']" />
                                                <span>Muat Ulang</span>
                                            </button>
                                        </div>

                                        <div class="grid grid-cols-1 sm:grid-cols-12 gap-2.5 items-stretch">
                                            <div class="sm:col-span-5 rounded-md border border-slate-300 bg-white overflow-hidden flex items-center justify-center min-h-[46px] relative">
                                                <img
                                                    :src="captchaImage"
                                                    alt="CAPTCHA Komentar"
                                                    class="w-full h-11 object-contain"
                                                    draggable="false"
                                                />
                                            </div>
                                            <div class="sm:col-span-7 relative">
                                                <KeyRound class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                                                <input
                                                    id="comment_captcha"
                                                    :value="form.captcha_code"
                                                    type="text"
                                                    required
                                                    maxlength="6"
                                                    autocomplete="off"
                                                    placeholder="KETIK 6 KODE"
                                                    class="w-full h-11 pl-9 pr-3 rounded-md border border-slate-300 bg-white text-sm font-extrabold tracking-[0.25em] uppercase text-[#024425] outline-none focus:border-[#006c3a]"
                                                    @input="handleCaptchaInput"
                                                />
                                            </div>
                                        </div>
                                        <p v-if="form.errors.captcha_code" class="text-xs text-rose-600 font-medium">
                                            {{ form.errors.captcha_code }}
                                        </p>
                                    </div>

                                    <div class="flex items-center justify-end">
                                        <button
                                            type="submit"
                                            :disabled="form.processing"
                                            class="nav-gloss inline-flex items-center gap-2 px-6 py-2.5 rounded-md text-xs sm:text-sm font-bold text-white bg-[#024425] hover:bg-[#006c3a] disabled:opacity-65 disabled:cursor-not-allowed transition-all shadow-xs cursor-pointer"
                                        >
                                            <Loader2 v-if="form.processing" class="w-4 h-4 animate-spin" />
                                            <Send v-else class="w-4 h-4" />
                                            <span>{{ form.processing ? 'Mengirim...' : 'Kirim Komentar' }}</span>
                                        </button>
                                    </div>
                                </form>
                            </div>
                        </template>
                    </section>
                </div>

                <!-- RIGHT SIDEBAR WIDGETS (4 cols, Sticky) -->
                <aside class="lg:col-span-4 space-y-6 lg:sticky lg:top-24">
                    <!-- Widget 1: Sedang Tren -->
                    <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                        <div class="px-5 py-3.5 bg-[#024425] text-white flex items-center gap-2">
                            <TrendingUp class="w-4 h-4 text-emerald-300" />
                            <h2 class="text-xs font-extrabold uppercase tracking-wider">
                                Sedang Tren
                            </h2>
                        </div>

                        <div class="divide-y divide-slate-100">
                            <article
                                v-for="(item, idx) in trendingNews"
                                :key="item.id"
                                class="p-4 flex items-start gap-3.5 hover:bg-emerald-50/40 transition-colors group"
                            >
                                <span class="text-xl font-extrabold text-[#006c3a]/30 group-hover:text-[#024425] tabular-nums leading-none pt-0.5 shrink-0 transition-colors">
                                    {{ String(idx + 1).padStart(2, '0') }}
                                </span>
                                <div class="min-w-0 space-y-1">
                                    <div class="flex items-center gap-1.5 text-[10px]">
                                        <span class="font-extrabold text-[#006c3a]">{{ item.category_code }}</span>
                                        <span class="text-slate-300">•</span>
                                        <span class="text-slate-400 inline-flex items-center gap-0.5">
                                            <Eye class="w-3 h-3" /> {{ item.views_count }}
                                        </span>
                                    </div>
                                    <h3 class="text-xs font-bold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                        <Link :href="`/berita/${item.slug}`">
                                            {{ item.title }}
                                        </Link>
                                    </h3>
                                </div>
                            </article>
                        </div>
                    </section>

                    <!-- Widget 2: Berita Terkait -->
                    <section
                        v-if="relatedNews.length > 0"
                        class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden"
                    >
                        <div class="px-5 py-3.5 border-b border-slate-100 flex items-center gap-2">
                            <BookOpen class="w-4 h-4 text-[#006c3a]" />
                            <h2 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                                Berita Terkait ({{ article.category_code }})
                            </h2>
                        </div>

                        <div class="divide-y divide-slate-100">
                            <article
                                v-for="rel in relatedNews"
                                :key="rel.id"
                                class="p-4 flex gap-3 hover:bg-slate-50 transition-colors group"
                            >
                                <div class="w-20 h-16 rounded-sm overflow-hidden bg-slate-100 shrink-0">
                                    <img
                                        :src="rel.featured_image || '/images/hero/hero_welcome_arch.jpg'"
                                        :alt="rel.title"
                                        loading="lazy"
                                        class="w-full h-full object-cover group-hover:scale-105 transition-transform duration-300"
                                    />
                                </div>
                                <div class="min-w-0 flex-1 space-y-1">
                                    <span class="block text-[10px] text-slate-400">
                                        {{ formatDate(rel.published_at) }}
                                    </span>
                                    <h3 class="text-xs font-bold text-slate-900 group-hover:text-[#024425] leading-snug line-clamp-2 transition-colors">
                                        <Link :href="`/berita/${rel.slug}`">
                                            {{ rel.title }}
                                        </Link>
                                    </h3>
                                </div>
                            </article>
                        </div>
                    </section>
                </aside>
            </div>
        </div>

        <!-- SOFT LIGHTWEIGHT IMAGE ZOOM LIGHTBOX -->
        <Transition
            enter-active-class="transition duration-200 ease-out"
            enter-from-class="opacity-0"
            enter-to-class="opacity-100"
            leave-active-class="transition duration-150 ease-in"
            leave-from-class="opacity-100"
            leave-to-class="opacity-0"
        >
            <div
                v-if="isLightboxOpen && lightboxSrc"
                class="fixed inset-0 z-50 bg-slate-950/90 backdrop-blur-sm flex flex-col items-center justify-center p-4 sm:p-8"
                role="dialog"
                aria-modal="true"
                :aria-label="lightboxCaption || article.title"
                @click.self="closeLightbox"
            >
                <!-- Top Controls -->
                <div class="fixed top-4 right-4 sm:top-6 sm:right-6 flex items-center gap-2 z-10">
                    <button
                        type="button"
                        :aria-label="isZoomed ? 'Perkecil gambar' : 'Perbesar gambar'"
                        class="w-10 h-10 rounded-md bg-white/15 hover:bg-white/25 text-white flex items-center justify-center backdrop-blur-md transition-colors cursor-pointer"
                        @click="isZoomed = !isZoomed"
                    >
                        <ZoomOut v-if="isZoomed" class="w-5 h-5" />
                        <ZoomIn v-else class="w-5 h-5" />
                    </button>
                    <button
                        type="button"
                        aria-label="Tutup pratinjau"
                        class="w-10 h-10 rounded-md bg-white/15 hover:bg-white/25 text-white flex items-center justify-center backdrop-blur-md transition-colors cursor-pointer"
                        @click="closeLightbox"
                    >
                        <X class="w-5 h-5" />
                    </button>
                </div>

                <!-- Zoomable Image Container -->
                <div class="max-w-5xl max-h-[82vh] overflow-auto rounded-md">
                    <img
                        :src="lightboxSrc"
                        :alt="lightboxCaption || article.title"
                        :class="[
                            isZoomed ? 'scale-150 cursor-zoom-out' : 'scale-100 cursor-zoom-in',
                            'max-h-[78vh] w-auto object-contain rounded-md shadow-2xl transition-transform duration-300 ease-out select-none',
                        ]"
                        @click="isZoomed = !isZoomed"
                    />
                </div>

                <!-- Interactive Caption Bar -->
                <p
                    v-if="lightboxCaption"
                    class="mt-3 max-w-2xl text-center text-xs sm:text-sm text-emerald-100/90 font-medium px-4"
                >
                    {{ lightboxCaption }}
                </p>
            </div>
        </Transition>
    </PublicLayout>
</template>

<style scoped>
.article-rich-content :deep(p) {
    margin-bottom: 1.15rem;
    text-align: justify;
}

.article-rich-content :deep(h2) {
    font-size: 1.25rem;
    font-weight: 800;
    color: #024425;
    margin-top: 1.5rem;
    margin-bottom: 0.65rem;
    line-height: 1.35;
}

.article-rich-content :deep(h3),
.article-rich-content :deep(h4) {
    font-size: 1.075rem;
    font-weight: 700;
    color: #0f172a;
    margin-top: 1.25rem;
    margin-bottom: 0.5rem;
}

.article-rich-content :deep(ul) {
    list-style-type: disc;
    padding-left: 1.5rem;
    margin-bottom: 1.15rem;
}

.article-rich-content :deep(ol) {
    list-style-type: decimal;
    padding-left: 1.5rem;
    margin-bottom: 1.15rem;
}

.article-rich-content :deep(li) {
    margin-bottom: 0.35rem;
    text-align: justify;
}

.article-rich-content :deep(blockquote) {
    margin: 1.5rem 0;
    padding: 1.25rem 1.5rem;
    border-left: 4px solid #006c3a;
    background-color: rgb(236 253 245 / 0.65);
    border-radius: 0 0.375rem 0.375rem 0;
    font-style: italic;
    color: #024425;
    font-weight: 500;
    text-align: justify;
}

.article-rich-content :deep(a) {
    color: #006c3a;
    text-decoration: underline;
    font-weight: 600;
}

.article-rich-content :deep(a:hover) {
    color: #024425;
}

.article-rich-content :deep(hr) {
    border: none;
    border-top: 1px solid #e2e8f0;
    margin: 1.5rem 0;
}

.article-rich-content :deep(figure.article-figure) {
    margin: 1.75rem 0;
    border: 1px solid #e2e8f0;
    border-radius: 0.375rem;
    overflow: hidden;
    background-color: #f8fafc;
}

.article-rich-content :deep(figure.article-figure-medium) {
    max-width: 75%;
    margin-left: auto;
    margin-right: auto;
}

.article-rich-content :deep(figure.article-figure img),
.article-rich-content :deep(img) {
    width: 100%;
    height: auto;
    display: block;
    cursor: zoom-in;
    transition: transform 0.35s ease;
}

.article-rich-content :deep(figure.article-figure img:hover) {
    transform: scale(1.015);
}

.article-rich-content :deep(figure figcaption) {
    padding: 0.65rem 1rem;
    font-size: 0.78rem;
    color: #64748b;
    text-align: center;
    background-color: #f8fafc;
    border-top: 1px solid #e2e8f0;
    line-height: 1.5;
}

.article-rich-content :deep(figure.article-embed) {
    margin: 1.75rem 0;
    border: 1px solid #e2e8f0;
    border-radius: 0.375rem;
    overflow: hidden;
    background-color: #f8fafc;
}

.article-rich-content :deep(.embed-ratio-video) {
    position: relative;
    width: 100%;
    padding-top: 56.25%;
    background-color: #0f172a;
}

.article-rich-content :deep(.embed-ratio-video iframe) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
}

.article-rich-content :deep(.embed-ratio-social iframe) {
    width: 100%;
    min-height: 520px;
    border: 0;
    display: block;
    background-color: #ffffff;
}

.article-rich-content :deep(.embed-ratio-tiktok iframe) {
    width: 100%;
    max-width: 345px;
    height: 600px;
    margin: 0.5rem auto;
    border: 0;
    display: block;
}
</style>
