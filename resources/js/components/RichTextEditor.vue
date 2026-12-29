<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { notify } from '@/lib/toast';
import {
    Bold,
    Italic,
    Underline,
    Strikethrough,
    AlignLeft,
    AlignCenter,
    AlignRight,
    AlignJustify,
    List,
    ListOrdered,
    Quote,
    Link2,
    Unlink,
    Minus,
    Undo2,
    Redo2,
    RemoveFormatting,
    Heading2,
    Heading3,
    Pilcrow,
    ImagePlus,
    PlaySquare,
    Upload,
    X,
    Loader2,
    CheckCircle2,
} from 'lucide-vue-next';

interface Props {
    modelValue: string;
    placeholder?: string;
    minHeight?: string;
}

const props = withDefaults(defineProps<Props>(), {
    placeholder: 'Tuliskan isi lengkap berita kegiatan, kebijakan, atau riset bidang terkait...',
    minHeight: '300px',
});

const emit = defineEmits<{
    (e: 'update:modelValue', value: string): void;
}>();

const editorRef = ref<HTMLDivElement | null>(null);
const isFocused = ref(false);
const activeFormats = ref<Record<string, boolean>>({});
const currentBlock = ref('p');
let savedSelectionRange: Range | null = null;

// Modal Sisip Gambar
const isImageModalOpen = ref(false);
const imageFile = ref<File | null>(null);
const imagePreview = ref<string | null>(null);
const imageCaption = ref('');
const imageSize = ref<'full' | 'medium'>('full');
const isUploadingImage = ref(false);

// Modal Embed Video / Sosial Media
const isEmbedModalOpen = ref(false);
const embedUrl = ref('');
const embedCaption = ref('');

const escapeHtml = (s: string): string =>
    s
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');

const normalizeInitialHtml = (val: string): string => {
    const trimmed = (val || '').trim();
    if (!trimmed) return '';
    if (!/<[a-z][\s\S]*>/i.test(trimmed)) {
        return trimmed
            .split(/\n{2,}/)
            .map((part) => {
                const line = part.trim();
                if (!line) return '';
                if (line.startsWith('>')) {
                    const cleaned = line.replace(/^>+\s*/, '').trim();
                    return `<blockquote>${escapeHtml(cleaned)}</blockquote>`;
                }
                return `<p>${escapeHtml(line).replace(/\n/g, '<br>')}</p>`;
            })
            .filter(Boolean)
            .join('');
    }
    return trimmed;
};

const plainTextStats = computed(() => {
    const raw = props.modelValue || '';
    const text = raw
        .replace(/<[^>]+>/g, ' ')
        .replace(/&nbsp;/gi, ' ')
        .replace(/\s+/g, ' ')
        .trim();
    const words = text ? text.split(/\s+/).length : 0;
    return { words, chars: text.length };
});

const saveSelection = () => {
    const sel = window.getSelection();
    if (sel && sel.rangeCount > 0 && editorRef.value?.contains(sel.anchorNode)) {
        savedSelectionRange = sel.getRangeAt(0).cloneRange();
    }
};

const restoreSelection = () => {
    editorRef.value?.focus();
    if (savedSelectionRange) {
        const sel = window.getSelection();
        if (sel) {
            sel.removeAllRanges();
            sel.addRange(savedSelectionRange);
        }
    }
};

const syncFromEditor = () => {
    if (!editorRef.value) return;
    const html = editorRef.value.innerHTML;
    const cleaned = html === '<br>' || html === '<p><br></p>' ? '' : html;
    emit('update:modelValue', cleaned);
    updateToolbarState();
};

const updateToolbarState = () => {
    saveSelection();
    try {
        activeFormats.value = {
            bold: document.queryCommandState('bold'),
            italic: document.queryCommandState('italic'),
            underline: document.queryCommandState('underline'),
            strikeThrough: document.queryCommandState('strikeThrough'),
            insertUnorderedList: document.queryCommandState('insertUnorderedList'),
            insertOrderedList: document.queryCommandState('insertOrderedList'),
            justifyLeft: document.queryCommandState('justifyLeft'),
            justifyCenter: document.queryCommandState('justifyCenter'),
            justifyRight: document.queryCommandState('justifyRight'),
            justifyFull: document.queryCommandState('justifyFull'),
        };
        const block = (document.queryCommandValue('formatBlock') || 'p').toLowerCase().replace(/[<>]/g, '');
        currentBlock.value = ['h2', 'h3', 'blockquote'].includes(block) ? block : 'p';
    } catch {
        // ignore selection state errors
    }
};

const exec = (command: string, value?: string) => {
    editorRef.value?.focus();
    document.execCommand(command, false, value);
    syncFromEditor();
};

const applyBlock = (tag: string) => {
    editorRef.value?.focus();
    document.execCommand('formatBlock', false, `<${tag}>`);
    syncFromEditor();
};

const handleBlockSelect = (event: Event) => {
    const val = (event.target as HTMLSelectElement).value;
    applyBlock(val);
};

const insertLink = () => {
    editorRef.value?.focus();
    const url = window.prompt('Masukkan URL tautan (harus diawali https:// atau /):', 'https://');
    if (!url) return;
    const trimmed = url.trim();
    if (!trimmed.startsWith('https://') && !trimmed.startsWith('http://') && !trimmed.startsWith('/')) {
        notify.error('Tautan Tidak Valid', 'URL harus diawali https://, http://, atau /.');
        return;
    }
    document.execCommand('createLink', false, trimmed);
    syncFromEditor();
};

const insertHtmlAtCursor = (htmlSnippet: string) => {
    restoreSelection();
    if (document.queryCommandSupported && document.queryCommandSupported('insertHTML')) {
        document.execCommand('insertHTML', false, htmlSnippet);
    } else if (editorRef.value) {
        editorRef.value.innerHTML += htmlSnippet;
    }
    syncFromEditor();
};

// --- UPLOAD GAMBAR INLINE + CAPTION ---
const openImageModal = () => {
    saveSelection();
    imageFile.value = null;
    imagePreview.value = null;
    imageCaption.value = '';
    imageSize.value = 'full';
    isImageModalOpen.value = true;
};

const closeImageModal = () => {
    isImageModalOpen.value = false;
    imageFile.value = null;
    imagePreview.value = null;
    imageCaption.value = '';
};

const onSelectInlineImage = (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.error('Format Ditolak', 'Hanya gambar JPG, PNG, atau WebP yang diperbolehkan.');
        input.value = '';
        return;
    }
    if (file.size > 4 * 1024 * 1024) {
        notify.error('Ukuran Terlalu Besar', 'Ukuran gambar maksimal 4 MB.');
        input.value = '';
        return;
    }

    imageFile.value = file;
    imagePreview.value = URL.createObjectURL(file);
};

const getCsrfToken = (): string => {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const uploadAndInsertImage = async () => {
    if (!imageFile.value || isUploadingImage.value) return;
    isUploadingImage.value = true;

    try {
        const fd = new FormData();
        fd.append('image', imageFile.value);

        const res = await fetch('/admin/berita/upload-media', {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'X-Requested-With': 'XMLHttpRequest',
                'X-XSRF-TOKEN': getCsrfToken(),
            },
            credentials: 'same-origin',
            body: fd,
        });

        if (!res.ok) {
            throw new Error('Gagal mengunggah gambar');
        }

        const data = (await res.json()) as { url: string };
        const captionClean = imageCaption.value.trim();
        const altText = escapeHtml(captionClean || 'Dokumentasi kegiatan BAPPERIDA Kabupaten Pringsewu');
        const figureClass = imageSize.value === 'medium' ? 'article-figure article-figure-medium' : 'article-figure';
        const figcaptionHtml = captionClean ? `<figcaption>${escapeHtml(captionClean)}</figcaption>` : '';

        const html = `<figure class="${figureClass}"><img src="${escapeHtml(data.url)}" alt="${altText}" loading="lazy">${figcaptionHtml}</figure><p><br></p>`;

        closeImageModal();
        insertHtmlAtCursor(html);
        notify.success('Gambar Disisipkan', 'Gambar berhasil diunggah dan dimasukkan ke dalam artikel.');
    } catch {
        notify.error('Gagal Mengunggah Gambar', 'Pastikan file gambar valid (JPG/PNG/WebP, maks 4 MB).');
    } finally {
        isUploadingImage.value = false;
    }
};

// --- EMBED VIDEO YOUTUBE & SOSIAL MEDIA ---
interface ParsedEmbed {
    provider: 'YouTube' | 'Instagram' | 'TikTok' | 'Facebook' | 'X / Twitter';
    embedSrc: string;
    ratioClass: 'embed-ratio-video' | 'embed-ratio-social' | 'embed-ratio-tiktok';
}

const parseSocialEmbedUrl = (rawUrl: string): ParsedEmbed | null => {
    const trimmed = rawUrl.trim();
    if (!trimmed) return null;

    let url: URL;
    try {
        url = new URL(trimmed.startsWith('http') ? trimmed : `https://${trimmed}`);
    } catch {
        return null;
    }

    const host = url.hostname.toLowerCase().replace(/^www\./, '');
    const path = url.pathname;

    // 1. YouTube (watch, youtu.be, shorts, embed)
    if (host === 'youtube.com' || host === 'm.youtube.com' || host === 'youtu.be') {
        let videoId = '';
        if (host === 'youtu.be') {
            videoId = path.split('/').filter(Boolean)[0] ?? '';
        } else if (path.startsWith('/shorts/')) {
            videoId = path.split('/').filter(Boolean)[1] ?? '';
        } else if (path.startsWith('/embed/')) {
            videoId = path.split('/').filter(Boolean)[1] ?? '';
        } else {
            videoId = url.searchParams.get('v') ?? '';
        }
        if (/^[a-zA-Z0-9_-]{6,20}$/.test(videoId)) {
            return {
                provider: 'YouTube',
                embedSrc: `https://www.youtube.com/embed/${videoId}`,
                ratioClass: 'embed-ratio-video',
            };
        }
    }

    // 2. Instagram (post /p/, reel /reel/, tv /tv/)
    if (host === 'instagram.com' || host === 'm.instagram.com') {
        const match = path.match(/^\/(p|reel|reels|tv)\/([a-zA-Z0-9_-]+)/i);
        if (match) {
            const kind = match[1].toLowerCase() === 'reels' ? 'reel' : match[1].toLowerCase();
            const code = match[2];
            return {
                provider: 'Instagram',
                embedSrc: `https://www.instagram.com/${kind}/${code}/embed/captioned/`,
                ratioClass: 'embed-ratio-social',
            };
        }
    }

    // 3. TikTok (/video/{id})
    if (host === 'tiktok.com' || host === 'm.tiktok.com') {
        const match = path.match(/\/video\/(\d+)/);
        if (match) {
            return {
                provider: 'TikTok',
                embedSrc: `https://www.tiktok.com/embed/v2/${match[1]}`,
                ratioClass: 'embed-ratio-tiktok',
            };
        }
    }

    // 4. Facebook (posts, videos, reel, share, fb.watch)
    if (host === 'facebook.com' || host === 'm.facebook.com' || host === 'web.facebook.com' || host === 'fb.watch') {
        const isVideo = path.includes('/videos/') || path.includes('/reel/') || host === 'fb.watch';
        const plugin = isVideo ? 'video.php' : 'post.php';
        return {
            provider: 'Facebook',
            embedSrc: `https://www.facebook.com/plugins/${plugin}?href=${encodeURIComponent(url.toString())}&show_text=true&width=500`,
            ratioClass: isVideo ? 'embed-ratio-video' : 'embed-ratio-social',
        };
    }

    // 5. X / Twitter (/status/{id})
    if (host === 'x.com' || host === 'twitter.com' || host === 'mobile.twitter.com') {
        const match = path.match(/\/status\/(\d+)/);
        if (match) {
            return {
                provider: 'X / Twitter',
                embedSrc: `https://platform.twitter.com/embed/Tweet.html?id=${match[1]}`,
                ratioClass: 'embed-ratio-social',
            };
        }
    }

    return null;
};

const detectedEmbed = computed(() => parseSocialEmbedUrl(embedUrl.value));

const openEmbedModal = () => {
    saveSelection();
    embedUrl.value = '';
    embedCaption.value = '';
    isEmbedModalOpen.value = true;
};

const closeEmbedModal = () => {
    isEmbedModalOpen.value = false;
    embedUrl.value = '';
    embedCaption.value = '';
};

const insertEmbed = () => {
    const parsed = detectedEmbed.value;
    if (!parsed) {
        notify.error(
            'URL Embed Tidak Didukung',
            'Masukkan tautan valid dari YouTube, Instagram, TikTok, Facebook, atau X/Twitter.'
        );
        return;
    }

    const captionClean = embedCaption.value.trim();
    const captionHtml = captionClean
        ? `<figcaption class="embed-caption">${escapeHtml(captionClean)}</figcaption>`
        : '';

    const html = `<figure class="article-embed"><div class="${parsed.ratioClass}"><iframe src="${escapeHtml(parsed.embedSrc)}" title="Embed ${parsed.provider}" loading="lazy" allowfullscreen referrerpolicy="strict-origin-when-cross-origin"></iframe></div>${captionHtml}</figure><p><br></p>`;

    closeEmbedModal();
    insertHtmlAtCursor(html);
    notify.success(`Embed ${parsed.provider} Disisipkan`, 'Konten video/media sosial berhasil dimasukkan ke artikel.');
};

const handlePaste = (event: ClipboardEvent) => {
    const text = event.clipboardData?.getData('text/plain');
    if (text !== undefined) {
        event.preventDefault();
        document.execCommand('insertText', false, text);
        syncFromEditor();
    }
};

onMounted(() => {
    if (editorRef.value) {
        editorRef.value.innerHTML = normalizeInitialHtml(props.modelValue);
    }
});

watch(
    () => props.modelValue,
    (newVal) => {
        if (!editorRef.value) return;
        const normalized = normalizeInitialHtml(newVal);
        if (editorRef.value.innerHTML !== normalized && !isFocused.value) {
            editorRef.value.innerHTML = normalized;
        }
        if (!newVal && editorRef.value.innerHTML !== '') {
            editorRef.value.innerHTML = '';
        }
    }
);
</script>

<template>
    <div
        :class="[
            isFocused ? 'border-[#006c3a] ring-2 ring-[#006c3a]/15' : 'border-slate-300',
            'rounded-md border bg-white overflow-hidden transition-all',
        ]"
    >
        <!-- Microsoft Word-style Formatting Toolbar -->
        <div
            class="flex flex-wrap items-center gap-1 px-2.5 py-2 bg-slate-50 border-b border-slate-200 select-none"
            role="toolbar"
            aria-label="Toolbar Editor Teks Berita"
        >
            <!-- Undo / Redo -->
            <div class="flex items-center gap-0.5 pr-1.5 border-r border-slate-200">
                <button
                    type="button"
                    title="Urungkan (Ctrl+Z)"
                    class="p-1.5 rounded-xs text-slate-600 hover:bg-slate-200/80 hover:text-slate-900 cursor-pointer"
                    @mousedown.prevent="exec('undo')"
                >
                    <Undo2 class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Ulangi (Ctrl+Y)"
                    class="p-1.5 rounded-xs text-slate-600 hover:bg-slate-200/80 hover:text-slate-900 cursor-pointer"
                    @mousedown.prevent="exec('redo')"
                >
                    <Redo2 class="w-3.5 h-3.5" />
                </button>
            </div>

            <!-- Block Style Selector -->
            <div class="flex items-center gap-1 pr-1.5 border-r border-slate-200">
                <select
                    :value="currentBlock"
                    title="Gaya Paragraf"
                    class="px-2 py-1 rounded-xs border border-slate-200 bg-white text-[11px] font-semibold text-slate-700 focus:border-[#006c3a] outline-none cursor-pointer"
                    @change="handleBlockSelect"
                >
                    <option value="p">Paragraf Normal</option>
                    <option value="h2">Judul Bagian (H2)</option>
                    <option value="h3">Subjudul (H3)</option>
                    <option value="blockquote">Kutipan (Blockquote)</option>
                </select>
                <button
                    type="button"
                    title="Paragraf Normal"
                    :class="[
                        currentBlock === 'p' ? 'bg-[#024425] text-white' : 'text-slate-600 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="applyBlock('p')"
                >
                    <Pilcrow class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Judul Bagian (H2)"
                    :class="[
                        currentBlock === 'h2' ? 'bg-[#024425] text-white' : 'text-slate-600 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="applyBlock('h2')"
                >
                    <Heading2 class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Subjudul (H3)"
                    :class="[
                        currentBlock === 'h3' ? 'bg-[#024425] text-white' : 'text-slate-600 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="applyBlock('h3')"
                >
                    <Heading3 class="w-3.5 h-3.5" />
                </button>
            </div>

            <!-- Inline Font Styles -->
            <div class="flex items-center gap-0.5 pr-1.5 border-r border-slate-200">
                <button
                    type="button"
                    title="Tebal (Ctrl+B)"
                    :class="[
                        activeFormats.bold ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('bold')"
                >
                    <Bold class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Miring (Ctrl+I)"
                    :class="[
                        activeFormats.italic ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('italic')"
                >
                    <Italic class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Garis Bawah (Ctrl+U)"
                    :class="[
                        activeFormats.underline ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('underline')"
                >
                    <Underline class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Coret Teks"
                    :class="[
                        activeFormats.strikeThrough ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('strikeThrough')"
                >
                    <Strikethrough class="w-3.5 h-3.5" />
                </button>
            </div>

            <!-- Alignment -->
            <div class="flex items-center gap-0.5 pr-1.5 border-r border-slate-200">
                <button
                    type="button"
                    title="Rata Kiri"
                    :class="[
                        activeFormats.justifyLeft ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('justifyLeft')"
                >
                    <AlignLeft class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Rata Tengah"
                    :class="[
                        activeFormats.justifyCenter ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('justifyCenter')"
                >
                    <AlignCenter class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Rata Kanan"
                    :class="[
                        activeFormats.justifyRight ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('justifyRight')"
                >
                    <AlignRight class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Rata Kanan-Kiri (Justify)"
                    :class="[
                        activeFormats.justifyFull ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('justifyFull')"
                >
                    <AlignJustify class="w-3.5 h-3.5" />
                </button>
            </div>

            <!-- Lists & Blockquote -->
            <div class="flex items-center gap-0.5 pr-1.5 border-r border-slate-200">
                <button
                    type="button"
                    title="Daftar Poin (Bullet)"
                    :class="[
                        activeFormats.insertUnorderedList ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('insertUnorderedList')"
                >
                    <List class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Daftar Bernomor"
                    :class="[
                        activeFormats.insertOrderedList ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="exec('insertOrderedList')"
                >
                    <ListOrdered class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Kutipan Narasumber (Blockquote)"
                    :class="[
                        currentBlock === 'blockquote' ? 'bg-[#024425] text-white' : 'text-slate-700 hover:bg-slate-200/80',
                        'p-1.5 rounded-xs cursor-pointer',
                    ]"
                    @mousedown.prevent="applyBlock(currentBlock === 'blockquote' ? 'p' : 'blockquote')"
                >
                    <Quote class="w-3.5 h-3.5" />
                </button>
            </div>

            <!-- Sisipkan Media: Gambar Komputer & Embed Video/Sosmed -->
            <div class="flex items-center gap-1 pr-1.5 border-r border-slate-200">
                <button
                    type="button"
                    title="Unggah & Sisipkan Gambar dari Komputer"
                    class="inline-flex items-center gap-1 px-2 py-1 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold transition-colors cursor-pointer"
                    @click="openImageModal"
                >
                    <ImagePlus class="w-3.5 h-3.5" />
                    <span>Gambar</span>
                </button>
                <button
                    type="button"
                    title="Sisipkan Embed YouTube, Instagram, TikTok, Facebook, X"
                    class="inline-flex items-center gap-1 px-2 py-1 rounded-xs bg-emerald-50 hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-200 text-[11px] font-bold transition-colors cursor-pointer"
                    @click="openEmbedModal"
                >
                    <PlaySquare class="w-3.5 h-3.5" />
                    <span>Embed Media</span>
                </button>
            </div>

            <!-- Link, Divider, Clear Format -->
            <div class="flex items-center gap-0.5">
                <button
                    type="button"
                    title="Sisipkan Tautan"
                    class="p-1.5 rounded-xs text-slate-700 hover:bg-slate-200/80 cursor-pointer"
                    @mousedown.prevent="insertLink"
                >
                    <Link2 class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Hapus Tautan"
                    class="p-1.5 rounded-xs text-slate-700 hover:bg-slate-200/80 cursor-pointer"
                    @mousedown.prevent="exec('unlink')"
                >
                    <Unlink class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Garis Pemisah"
                    class="p-1.5 rounded-xs text-slate-700 hover:bg-slate-200/80 cursor-pointer"
                    @mousedown.prevent="exec('insertHorizontalRule')"
                >
                    <Minus class="w-3.5 h-3.5" />
                </button>
                <button
                    type="button"
                    title="Bersihkan Format"
                    class="p-1.5 rounded-xs text-slate-700 hover:bg-rose-50 hover:text-rose-700 cursor-pointer"
                    @mousedown.prevent="exec('removeFormat')"
                >
                    <RemoveFormatting class="w-3.5 h-3.5" />
                </button>
            </div>
        </div>

        <!-- Editable Document Surface -->
        <div
            ref="editorRef"
            contenteditable="true"
            :data-placeholder="placeholder"
            :style="{ minHeight }"
            class="rte-surface px-4 py-3.5 text-xs sm:text-sm text-slate-800 leading-[1.8] outline-none max-h-[540px] overflow-y-auto"
            @input="syncFromEditor"
            @keyup="updateToolbarState"
            @mouseup="updateToolbarState"
            @focus="isFocused = true"
            @blur="isFocused = false"
            @paste="handlePaste"
        />

        <!-- Word-style Status Bar -->
        <div class="px-3.5 py-1.5 bg-slate-50 border-t border-slate-200/80 flex items-center justify-between text-[11px] text-slate-500">
            <span>Editor Artikel BAPPERIDA • Mendukung Gambar &amp; Embed Sosmed</span>
            <span class="tabular-nums font-medium">
                {{ plainTextStats.words }} kata • {{ plainTextStats.chars }} karakter
            </span>
        </div>
    </div>

    <!-- MODAL UNGGAH & SISIPKAN GAMBAR BERCAMPTION -->
    <Teleport to="body">
        <div
            v-if="isImageModalOpen"
            class="fixed inset-0 z-[100] bg-slate-950/60 backdrop-blur-xs flex items-center justify-center p-4"
            @click.self="closeImageModal"
        >
            <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-lg overflow-hidden">
                <div class="px-5 py-3.5 bg-[#024425] text-white flex items-center justify-between">
                    <h4 class="text-sm font-bold flex items-center gap-2">
                        <ImagePlus class="w-4 h-4 text-emerald-300" />
                        <span>Sisipkan Gambar dari Komputer</span>
                    </h4>
                    <button
                        type="button"
                        class="p-1 rounded-xs hover:bg-white/15 text-emerald-100 cursor-pointer"
                        @click="closeImageModal"
                    >
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <div class="p-5 space-y-4">
                    <div>
                        <label class="block text-xs font-bold text-slate-700 mb-1.5">
                            Pilih File Gambar <span class="text-rose-600">*</span>
                        </label>
                        <label
                            class="relative flex flex-col items-center justify-center border border-dashed border-slate-300 hover:border-[#006c3a] rounded-md bg-slate-50 overflow-hidden min-h-[170px] cursor-pointer transition-colors"
                        >
                            <img
                                v-if="imagePreview"
                                :src="imagePreview"
                                alt="Pratinjau Gambar"
                                class="w-full max-h-56 object-contain bg-slate-100"
                            />
                            <div v-else class="p-6 text-center space-y-1.5">
                                <Upload class="w-7 h-7 text-[#006c3a] mx-auto" />
                                <p class="text-xs font-bold text-slate-700">Klik untuk memilih gambar dari komputer</p>
                                <p class="text-[11px] text-slate-400">JPG, PNG, atau WebP • Maksimal 4 MB</p>
                            </div>
                            <input
                                type="file"
                                accept="image/jpeg,image/png,image/webp"
                                class="hidden"
                                @change="onSelectInlineImage"
                            />
                        </label>
                    </div>

                    <div>
                        <label for="inline_img_caption" class="block text-xs font-bold text-slate-700 mb-1">
                            Caption / Keterangan Gambar (Opsional)
                        </label>
                        <input
                            id="inline_img_caption"
                            v-model="imageCaption"
                            type="text"
                            maxlength="240"
                            placeholder="Contoh: Kepala BAPPERIDA membuka forum Musrenbang RKPD 2027..."
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                        />
                    </div>

                    <div>
                        <span class="block text-xs font-bold text-slate-700 mb-1.5">Ukuran Tampilan</span>
                        <div class="grid grid-cols-2 gap-2">
                            <button
                                type="button"
                                :class="[
                                    imageSize === 'full'
                                        ? 'border-[#024425] bg-emerald-50 text-[#024425] font-bold'
                                        : 'border-slate-200 bg-white text-slate-600 font-medium',
                                    'px-3 py-2 rounded-sm border text-xs cursor-pointer',
                                ]"
                                @click="imageSize = 'full'"
                            >
                                Lebar Penuh (100%)
                            </button>
                            <button
                                type="button"
                                :class="[
                                    imageSize === 'medium'
                                        ? 'border-[#024425] bg-emerald-50 text-[#024425] font-bold'
                                        : 'border-slate-200 bg-white text-slate-600 font-medium',
                                    'px-3 py-2 rounded-sm border text-xs cursor-pointer',
                                ]"
                                @click="imageSize = 'medium'"
                            >
                                Sedang (Tengah)
                            </button>
                        </div>
                    </div>

                    <div class="pt-2 border-t border-slate-100 flex items-center justify-end gap-2">
                        <button
                            type="button"
                            class="px-4 py-2 rounded-sm border border-slate-200 text-xs font-semibold text-slate-600 hover:bg-slate-50 cursor-pointer"
                            @click="closeImageModal"
                        >
                            Batal
                        </button>
                        <button
                            type="button"
                            :disabled="!imageFile || isUploadingImage"
                            class="inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] disabled:opacity-50 text-white text-xs font-bold cursor-pointer"
                            @click="uploadAndInsertImage"
                        >
                            <Loader2 v-if="isUploadingImage" class="w-3.5 h-3.5 animate-spin" />
                            <Upload v-else class="w-3.5 h-3.5" />
                            <span>{{ isUploadingImage ? 'Mengunggah...' : 'Unggah & Sisipkan' }}</span>
                        </button>
                    </div>
                </div>
            </div>
        </div>
    </Teleport>

    <!-- MODAL EMBED VIDEO YOUTUBE & SOSIAL MEDIA -->
    <Teleport to="body">
        <div
            v-if="isEmbedModalOpen"
            class="fixed inset-0 z-[100] bg-slate-950/60 backdrop-blur-xs flex items-center justify-center p-4"
            @click.self="closeEmbedModal"
        >
            <div class="bg-white rounded-md border border-slate-200 shadow-2xl w-full max-w-lg overflow-hidden">
                <div class="px-5 py-3.5 bg-[#024425] text-white flex items-center justify-between">
                    <h4 class="text-sm font-bold flex items-center gap-2">
                        <PlaySquare class="w-4 h-4 text-emerald-300" />
                        <span>Sisipkan Embed Video &amp; Sosial Media</span>
                    </h4>
                    <button
                        type="button"
                        class="p-1 rounded-xs hover:bg-white/15 text-emerald-100 cursor-pointer"
                        @click="closeEmbedModal"
                    >
                        <X class="w-4 h-4" />
                    </button>
                </div>

                <div class="p-5 space-y-4">
                    <div class="flex flex-wrap gap-1.5 text-[10px] font-bold">
                        <span class="px-2 py-0.5 rounded-xs bg-rose-50 text-rose-700 border border-rose-200">YouTube</span>
                        <span class="px-2 py-0.5 rounded-xs bg-pink-50 text-pink-700 border border-pink-200">Instagram (Post/Reel)</span>
                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-800 border border-slate-200">TikTok</span>
                        <span class="px-2 py-0.5 rounded-xs bg-blue-50 text-blue-700 border border-blue-200">Facebook</span>
                        <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 border border-slate-200">X / Twitter</span>
                    </div>

                    <div>
                        <label for="embed_url_input" class="block text-xs font-bold text-slate-700 mb-1">
                            Tempelkan Tautan (URL) Video atau Postingan <span class="text-rose-600">*</span>
                        </label>
                        <input
                            id="embed_url_input"
                            v-model="embedUrl"
                            type="url"
                            placeholder="https://www.youtube.com/watch?v=... atau link Instagram/TikTok/Facebook"
                            class="w-full px-3 py-2.5 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                        />

                        <div v-if="detectedEmbed" class="mt-2 inline-flex items-center gap-1.5 px-2.5 py-1 rounded-xs bg-emerald-50 border border-emerald-200 text-[11px] font-bold text-[#024425]">
                            <CheckCircle2 class="w-3.5 h-3.5 text-[#006c3a]" />
                            <span>Terdeteksi otomatis: {{ detectedEmbed.provider }}</span>
                        </div>
                        <p v-else-if="embedUrl.trim().length > 8" class="mt-1.5 text-[11px] text-rose-600 font-medium">
                            URL belum dikenali. Gunakan tautan publik dari YouTube, Instagram, TikTok, Facebook, atau X/Twitter.
                        </p>
                    </div>

                    <div>
                        <label for="embed_caption_input" class="block text-xs font-bold text-slate-700 mb-1">
                            Caption / Keterangan Embed (Opsional)
                        </label>
                        <input
                            id="embed_caption_input"
                            v-model="embedCaption"
                            type="text"
                            maxlength="240"
                            placeholder="Contoh: Liputan dokumentasi kegiatan BAPPERIDA Pringsewu..."
                            class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs text-slate-800 focus:border-[#006c3a] outline-none"
                        />
                    </div>

                    <div class="pt-2 border-t border-slate-100 flex items-center justify-end gap-2">
                        <button
                            type="button"
                            class="px-4 py-2 rounded-sm border border-slate-200 text-xs font-semibold text-slate-600 hover:bg-slate-50 cursor-pointer"
                            @click="closeEmbedModal"
                        >
                            Batal
                        </button>
                        <button
                            type="button"
                            :disabled="!detectedEmbed"
                            class="inline-flex items-center gap-1.5 px-4 py-2 rounded-sm bg-[#024425] hover:bg-[#006c3a] disabled:opacity-50 text-white text-xs font-bold cursor-pointer"
                            @click="insertEmbed"
                        >
                            <PlaySquare class="w-3.5 h-3.5" />
                            <span>Sisipkan Embed</span>
                        </button>
                    </div>
                </div>
            </div>
        </div>
    </Teleport>
</template>

<style scoped>
.rte-surface:empty::before {
    content: attr(data-placeholder);
    color: #94a3b8;
    pointer-events: none;
}

.rte-surface :deep(p) {
    margin-bottom: 0.75rem;
    text-align: justify;
}

.rte-surface :deep(h2) {
    font-size: 1.15rem;
    font-weight: 800;
    color: #024425;
    margin-top: 1rem;
    margin-bottom: 0.5rem;
}

.rte-surface :deep(h3) {
    font-size: 1rem;
    font-weight: 700;
    color: #0f172a;
    margin-top: 0.85rem;
    margin-bottom: 0.4rem;
}

.rte-surface :deep(ul) {
    list-style-type: disc;
    padding-left: 1.4rem;
    margin-bottom: 0.75rem;
}

.rte-surface :deep(ol) {
    list-style-type: decimal;
    padding-left: 1.4rem;
    margin-bottom: 0.75rem;
}

.rte-surface :deep(blockquote) {
    border-left: 4px solid #006c3a;
    background-color: #ecfdf5;
    padding: 0.75rem 1rem;
    margin: 0.85rem 0;
    border-radius: 0 0.375rem 0.375rem 0;
    font-style: italic;
    color: #024425;
}

.rte-surface :deep(a) {
    color: #006c3a;
    text-decoration: underline;
    font-weight: 600;
}

.rte-surface :deep(hr) {
    border: none;
    border-top: 1px solid #cbd5e1;
    margin: 1rem 0;
}

.rte-surface :deep(figure.article-figure) {
    margin: 1rem 0;
    border: 1px solid #e2e8f0;
    border-radius: 0.375rem;
    overflow: hidden;
    background-color: #f8fafc;
}

.rte-surface :deep(figure.article-figure-medium) {
    max-width: 72%;
    margin-left: auto;
    margin-right: auto;
}

.rte-surface :deep(figure.article-figure img) {
    width: 100%;
    height: auto;
    display: block;
}

.rte-surface :deep(figure figcaption) {
    padding: 0.5rem 0.75rem;
    font-size: 0.75rem;
    color: #64748b;
    text-align: center;
    background-color: #f8fafc;
    border-top: 1px solid #e2e8f0;
}

.rte-surface :deep(figure.article-embed) {
    margin: 1rem 0;
    border: 1px solid #cbd5e1;
    border-radius: 0.375rem;
    overflow: hidden;
    background-color: #f8fafc;
}

.rte-surface :deep(.embed-ratio-video) {
    position: relative;
    width: 100%;
    padding-top: 56.25%;
}

.rte-surface :deep(.embed-ratio-video iframe) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    border: 0;
}

.rte-surface :deep(.embed-ratio-social iframe) {
    width: 100%;
    min-height: 460px;
    border: 0;
    display: block;
}

.rte-surface :deep(.embed-ratio-tiktok iframe) {
    width: 100%;
    max-width: 340px;
    height: 580px;
    margin: 0 auto;
    border: 0;
    display: block;
}
</style>
