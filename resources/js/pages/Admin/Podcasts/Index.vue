<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import { confirmAction } from '@/lib/swal';
import {
    Headphones,
    Video,
    Plus,
    Pencil,
    Trash2,
    Save,
    Loader2,
    X,
    CheckCircle2,
    PauseCircle,
    ExternalLink,
    Upload,
    Image as ImageIcon,
    Music,
} from 'lucide-vue-next';

interface PodcastItem {
    id: string;
    media_type: string;
    episode_number: number;
    title: string;
    host_or_guest: string;
    category: string;
    duration_label: string;
    description: string;
    cover_image: string | null;
    audio_path: string | null;
    youtube_url: string | null;
    published_date: string;
    play_count: number;
    is_featured: boolean;
    is_active: boolean;
}

interface Props {
    episodes: PodcastItem[];
}

const props = defineProps<Props>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Admin', href: '/admin/dashboard' },
    { label: 'Publikasi & Konten' },
    { label: 'SWARA BAPPERIDA (Podcast)' },
];

const typeFilter = ref<'all' | 'audio' | 'video'>('all');
const editingId = ref<string | null>(null);
const togglingId = ref<string | null>(null);
const coverPreview = ref<string | null>(null);
const audioPreviewUrl = ref<string | null>(null);
const audioFileName = ref<string | null>(null);
const coverInput = ref<HTMLInputElement | null>(null);
const audioInput = ref<HTMLInputElement | null>(null);

const filteredEpisodes = computed(() => {
    if (typeFilter.value === 'all') return props.episodes;
    return props.episodes.filter((e) => e.media_type === typeFilter.value);
});

const form = useForm({
    media_type: 'audio',
    episode_number: (props.episodes.length || 0) + 1,
    title: '',
    host_or_guest: 'Host: Tim Swara BAPPERIDA • Narasumber: ',
    category: 'Perencanaan',
    duration_label: '18:00',
    description: '',
    youtube_url: '',
    published_date: '2026-03-20',
    is_featured: false,
    is_active: true,
    cover_file: null as File | null,
    audio_file: null as File | null,
});

const onSelectCover = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.cover_file = file;
    coverPreview.value = URL.createObjectURL(file);
};

const onSelectAudio = (e: Event) => {
    const file = (e.target as HTMLInputElement).files?.[0];
    if (!file) return;
    form.audio_file = file;
    audioFileName.value = file.name;
    audioPreviewUrl.value = URL.createObjectURL(file);
};

const startEdit = (ep: PodcastItem) => {
    editingId.value = ep.id;
    form.media_type = ep.media_type;
    form.episode_number = ep.episode_number;
    form.title = ep.title;
    form.host_or_guest = ep.host_or_guest;
    form.category = ep.category;
    form.duration_label = ep.duration_label;
    form.description = ep.description;
    form.youtube_url = ep.youtube_url ?? '';
    form.published_date = ep.published_date;
    form.is_featured = ep.is_featured;
    form.is_active = ep.is_active;
    form.cover_file = null;
    form.audio_file = null;
    coverPreview.value = ep.cover_image;
    audioPreviewUrl.value = ep.audio_path;
    audioFileName.value = ep.audio_path ? 'Audio sudah terunggah (unggah baru untuk mengganti)' : null;
    if (coverInput.value) coverInput.value.value = '';
    if (audioInput.value) audioInput.value.value = '';
    form.clearErrors();
    window.scrollTo({ top: 0, behavior: 'smooth' });
};

const cancelEdit = () => {
    editingId.value = null;
    form.reset();
    form.media_type = 'audio';
    form.episode_number = (props.episodes.length || 0) + 1;
    form.host_or_guest = 'Host: Tim Swara BAPPERIDA • Narasumber: ';
    form.category = 'Perencanaan';
    form.duration_label = '18:00';
    form.published_date = '2026-03-20';
    form.is_active = true;
    form.cover_file = null;
    form.audio_file = null;
    coverPreview.value = null;
    audioPreviewUrl.value = null;
    audioFileName.value = null;
    if (coverInput.value) coverInput.value.value = '';
    if (audioInput.value) audioInput.value.value = '';
    form.clearErrors();
};

const submitForm = () => {
    if (form.processing) return;
    const url = editingId.value ? `/admin/swara-bapperida/${editingId.value}` : '/admin/swara-bapperida';
    form.post(url, {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => {
            notify.success(
                editingId.value ? 'Episode Diperbarui' : 'Episode Ditambahkan',
                'Konten SWARA BAPPERIDA berhasil disimpan ke MariaDB.'
            );
            cancelEdit();
        },
        onError: (errors: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errors)[0] || 'Periksa kembali file audio/cover atau tautan YouTube.');
        },
    });
};

const handleToggle = (ep: PodcastItem) => {
    if (togglingId.value) return;
    togglingId.value = ep.id;
    router.patch(
        `/admin/swara-bapperida/${ep.id}/toggle`,
        {},
        {
            preserveScroll: true,
            onSuccess: () => notify.info('Status Diperbarui', `Episode #${ep.episode_number} diperbarui.`),
            onFinish: () => {
                togglingId.value = null;
            },
        }
    );
};

const handleDelete = async (ep: PodcastItem) => {
    const ok = await confirmAction({
        title: 'Hapus Episode SWARA BAPPERIDA?',
        text: `Episode #${ep.episode_number} "${ep.title}" akan dihapus dari halaman publik podcast.`,
        confirmButtonText: 'Ya, Hapus',
        cancelButtonText: 'Batal',
        isDestructive: true,
    });
    if (!ok) return;
    router.delete(`/admin/swara-bapperida/${ep.id}`, {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Episode Dihapus', `Episode #${ep.episode_number} berhasil dihapus.`);
            if (editingId.value === ep.id) cancelEdit();
        },
    });
};
</script>

<template>
    <Head title="SWARA BAPPERIDA (Podcast) - Admin BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="SWARA BAPPERIDA (Podcast)" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div>
                    <h2 class="text-xl font-extrabold text-slate-900 tracking-tight">
                        Pengelolaan Audio &amp; Video Podcast SWARA BAPPERIDA
                    </h2>
                    <p class="text-xs sm:text-sm text-slate-500 mt-0.5">
                        Unggah langsung file audio podcast (MP3/WAV/OGG/M4A maks 50 MB) beserta cover album dan preview, atau tambahkan episode Video Podcast YouTube.
                    </p>
                </div>
                <a
                    href="/swara-bapperida"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="inline-flex items-center gap-1.5 px-3.5 py-2 rounded-md border border-slate-200 bg-white hover:bg-emerald-50 text-xs font-bold text-[#024425] self-start sm:self-auto"
                >
                    <Headphones class="w-3.5 h-3.5 text-[#006c3a]" />
                    <span>Buka Halaman Podcast</span>
                    <ExternalLink class="w-3.5 h-3.5" />
                </a>
            </div>

            <!-- Form Tambah / Ubah Episode -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs p-5 sm:p-6">
                <div class="flex items-center justify-between pb-3 mb-5 border-b border-slate-100">
                    <h3 class="text-sm font-bold text-[#024425] flex items-center gap-2">
                        <Pencil v-if="editingId" class="w-4 h-4 text-[#006c3a]" />
                        <Plus v-else class="w-4 h-4 text-[#006c3a]" />
                        <span>{{ editingId ? `Ubah Episode #${form.episode_number}` : 'Tambah Episode Audio / Video Podcast Baru' }}</span>
                    </h3>
                    <button v-if="editingId" type="button" class="text-xs font-semibold text-slate-500 hover:text-slate-800 cursor-pointer" @click="cancelEdit">
                        <X class="w-3.5 h-3.5 inline" /> Batal
                    </button>
                </div>

                <form @submit.prevent="submitForm" class="grid grid-cols-1 md:grid-cols-12 gap-4">
                    <div class="md:col-span-3">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Jenis Podcast *</label>
                        <select v-model="form.media_type" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="audio">Audio Podcast (Upload MP3/WAV)</option>
                            <option value="video">Video Podcast (YouTube)</option>
                        </select>
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">No. Episode *</label>
                        <input v-model.number="form.episode_number" type="number" min="1" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-bold outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-7">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Judul Episode *</label>
                        <input v-model="form.title" type="text" required placeholder="Contoh: Arah Pembangunan Kabupaten Pringsewu 2026..." class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-semibold outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-5">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Host &amp; Narasumber</label>
                        <input v-model="form.host_or_guest" type="text" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-3">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Kategori Topik</label>
                        <select v-model="form.category" class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs font-semibold outline-none focus:border-[#006c3a]">
                            <option value="Perencanaan">Perencanaan</option>
                            <option value="Inovasi Daerah">Inovasi Daerah</option>
                            <option value="Stunting & SDM">Stunting &amp; SDM</option>
                            <option value="Ekonomi & UMKM">Ekonomi &amp; UMKM</option>
                            <option value="Infrastruktur">Infrastruktur</option>
                        </select>
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Durasi (mm:ss)</label>
                        <input v-model="form.duration_label" type="text" placeholder="18:45" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs font-mono outline-none focus:border-[#006c3a]" />
                    </div>
                    <div class="md:col-span-2">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tanggal Rilis</label>
                        <input v-model="form.published_date" type="date" class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-12">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Deskripsi / Ringkasan Episode *</label>
                        <textarea v-model="form.description" rows="2" required class="w-full px-3 py-2 rounded-md border border-slate-300 text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <!-- Cover Album Upload -->
                    <div class="md:col-span-5 flex items-center gap-3 p-3 rounded-sm bg-slate-50 border border-slate-200/80">
                        <div class="w-16 h-16 rounded-xs border border-dashed border-slate-300 bg-white overflow-hidden flex items-center justify-center shrink-0">
                            <img v-if="coverPreview" :src="coverPreview" alt="Cover" class="w-full h-full object-cover" />
                            <ImageIcon v-else class="w-5 h-5 text-slate-400" />
                        </div>
                        <div class="space-y-1">
                            <span class="block text-[11px] font-bold text-slate-700">Cover Album (JPG/PNG/WebP, Maks 4 MB)</span>
                            <label for="podcast_cover_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-white hover:bg-[#024425] text-[#024425] hover:text-white border border-emerald-300 text-[11px] font-bold cursor-pointer transition-colors">
                                <Upload class="w-3 h-3" />
                                <span>{{ coverPreview ? 'Ganti Cover' : 'Unggah Cover' }}</span>
                            </label>
                            <input id="podcast_cover_upload" ref="coverInput" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onSelectCover" />
                        </div>
                    </div>

                    <!-- Audio File Upload + Instant Audio Preview OR YouTube URL -->
                    <div v-if="form.media_type === 'audio'" class="md:col-span-7 p-3 rounded-sm bg-emerald-50/50 border border-emerald-200 space-y-2.5">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <div class="flex items-center gap-2">
                                <Music class="w-4 h-4 text-[#024425]" />
                                <span class="text-[11px] font-bold text-[#024425]">File Audio Podcast (MP3/WAV/OGG/M4A, Maks 50 MB)</span>
                            </div>
                            <label for="podcast_audio_upload" class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-xs bg-[#024425] hover:bg-[#006c3a] text-white text-[11px] font-bold cursor-pointer transition-colors">
                                <Upload class="w-3 h-3" />
                                <span>{{ audioFileName ? 'Ganti Audio' : 'Pilih File Audio' }}</span>
                            </label>
                            <input id="podcast_audio_upload" ref="audioInput" type="file" accept="audio/mpeg,audio/wav,audio/ogg,audio/mp4,.mp3,.wav,.ogg,.m4a" class="hidden" @change="onSelectAudio" />
                        </div>
                        <p v-if="audioFileName" class="text-[11px] font-semibold text-[#006c3a] truncate">{{ audioFileName }}</p>
                        <!-- Live Audio Preview Player in Admin -->
                        <audio v-if="audioPreviewUrl" :src="audioPreviewUrl" controls class="w-full h-9" />
                    </div>

                    <div v-else class="md:col-span-7 p-3 rounded-sm bg-slate-50 border border-slate-200/80 flex flex-col justify-center">
                        <label class="block text-xs font-bold text-slate-700 mb-1">Tautan Video Podcast YouTube *</label>
                        <input v-model="form.youtube_url" type="url" required placeholder="https://www.youtube.com/watch?v=..." class="w-full px-3 py-2 rounded-md border border-slate-300 bg-white text-xs outline-none focus:border-[#006c3a]" />
                    </div>

                    <div class="md:col-span-12 flex items-center justify-between gap-3 pt-1">
                        <label class="flex items-center gap-2 text-xs font-semibold text-slate-700 cursor-pointer">
                            <input v-model="form.is_active" type="checkbox" class="w-4 h-4 accent-[#024425]" />
                            <span>Tampilkan episode di /swara-bapperida</span>
                        </label>
                        <button type="submit" :disabled="form.processing" class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-md bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer">
                            <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                            <Save v-else class="w-3.5 h-3.5" />
                            <span>{{ editingId ? 'Simpan Perubahan' : 'Publikasikan Episode' }}</span>
                        </button>
                    </div>
                </form>
            </section>

            <!-- Daftar Episode -->
            <section class="bg-white rounded-md border border-slate-200/90 shadow-2xs overflow-hidden">
                <div class="px-5 py-3.5 border-b border-slate-100 flex flex-wrap items-center justify-between gap-2">
                    <h3 class="text-xs font-extrabold uppercase tracking-wider text-[#024425]">
                        Daftar Episode SWARA BAPPERIDA ({{ filteredEpisodes.length }})
                    </h3>
                    <div class="flex items-center gap-1.5">
                        <button type="button" :class="[typeFilter === 'all' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="typeFilter = 'all'">
                            Semua ({{ episodes.length }})
                        </button>
                        <button type="button" :class="[typeFilter === 'audio' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="typeFilter = 'audio'">
                            Audio
                        </button>
                        <button type="button" :class="[typeFilter === 'video' ? 'bg-[#024425] text-white' : 'bg-slate-100 text-slate-700', 'px-2.5 py-1 rounded-xs text-[11px] font-bold cursor-pointer']" @click="typeFilter = 'video'">
                            Video YouTube
                        </button>
                    </div>
                </div>

                <ul class="divide-y divide-slate-100">
                    <li v-for="ep in filteredEpisodes" :key="ep.id" class="px-5 py-4 flex flex-col lg:flex-row lg:items-center justify-between gap-3 hover:bg-slate-50/70">
                        <div class="flex items-start gap-3 min-w-0 flex-1">
                            <div class="w-14 h-14 rounded-xs bg-slate-100 border border-slate-200 overflow-hidden shrink-0">
                                <img v-if="ep.cover_image" :src="ep.cover_image" :alt="ep.title" class="w-full h-full object-cover" />
                                <div v-else class="w-full h-full flex items-center justify-center text-[#024425]">
                                    <Headphones v-if="ep.media_type === 'audio'" class="w-5 h-5" />
                                    <Video v-else class="w-5 h-5" />
                                </div>
                            </div>
                            <div class="space-y-1.5 min-w-0 flex-1">
                                <div class="flex flex-wrap items-center gap-1.5">
                                    <span :class="[ep.media_type === 'video' ? 'bg-rose-700' : 'bg-[#024425]', 'px-2 py-0.5 rounded-xs text-white text-[10px] font-bold uppercase']">
                                        {{ ep.media_type === 'video' ? 'Video' : 'Audio' }} #{{ ep.episode_number }}
                                    </span>
                                    <span class="px-2 py-0.5 rounded-xs bg-slate-100 text-slate-700 text-[10px] font-bold">{{ ep.category }}</span>
                                    <span class="text-[10px] font-mono text-slate-400">{{ ep.duration_label }}</span>
                                    <span :class="[ep.is_active ? 'bg-emerald-50 text-[#024425] border-emerald-200' : 'bg-slate-100 text-slate-500 border-slate-200', 'inline-flex items-center gap-1 px-2 py-0.5 rounded-xs text-[10px] font-bold border']">
                                        <CheckCircle2 v-if="ep.is_active" class="w-2.5 h-2.5 text-[#006c3a]" />
                                        <PauseCircle v-else class="w-2.5 h-2.5" />
                                        <span>{{ ep.is_active ? 'Aktif' : 'Sembunyi' }}</span>
                                    </span>
                                </div>
                                <h4 class="text-xs sm:text-sm font-bold text-slate-900">{{ ep.title }}</h4>
                                <audio v-if="ep.media_type === 'audio' && ep.audio_path" :src="ep.audio_path" controls preload="none" class="h-8 max-w-sm w-full" />
                            </div>
                        </div>

                        <div class="flex items-center gap-1.5 shrink-0 self-end lg:self-center">
                            <button type="button" :disabled="togglingId === ep.id" class="px-2.5 py-1.5 rounded-xs text-[11px] font-semibold border border-slate-200 bg-white hover:bg-slate-100 cursor-pointer" @click="handleToggle(ep)">
                                {{ ep.is_active ? 'Sembunyikan' : 'Tampilkan' }}
                            </button>
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-emerald-50 text-slate-600 hover:text-[#024425] cursor-pointer" @click="startEdit(ep)">
                                <Pencil class="w-3.5 h-3.5" />
                            </button>
                            <button type="button" class="p-1.5 rounded-xs border border-slate-200 bg-white hover:bg-rose-50 text-slate-600 hover:text-rose-700 cursor-pointer" @click="handleDelete(ep)">
                                <Trash2 class="w-3.5 h-3.5" />
                            </button>
                        </div>
                    </li>
                </ul>
            </section>
        </div>
    </AdminLayout>
</template>
