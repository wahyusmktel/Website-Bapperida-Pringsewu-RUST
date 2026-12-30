<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue';
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import AdminLayout, { type BreadcrumbItem } from '@/layouts/AdminLayout.vue';
import { notify } from '@/lib/toast';
import {
    Camera,
    Image as ImageIcon,
    Save,
    Loader2,
    MapPin,
    ShieldCheck,
    Mail,
    Phone,
    Briefcase,
    Clock,
    Settings,
    Move,
    Check,
    X,
    ZoomIn,
} from 'lucide-vue-next';

interface ProfileUser {
    id: string;
    name: string;
    email: string;
    role: string;
    district_name?: string | null;
    village_name?: string | null;
    avatar_path?: string | null;
    cover_path?: string | null;
    phone?: string | null;
    position_title?: string | null;
    bio?: string | null;
    last_login_at?: string | null;
    last_login_ip?: string | null;
}

interface LogItem {
    id: string;
    action: string;
    description: string;
    ip_address?: string | null;
    created_at: string;
}

const props = defineProps<{
    profile: ProfileUser;
    recentLogs: LogItem[];
}>();

const breadcrumbs: BreadcrumbItem[] = [
    { label: 'Dashboard', href: '/admin/dashboard' },
    { label: 'Profil Akun' },
];

const avatarInputRef = ref<HTMLInputElement | null>(null);
const coverInputRef = ref<HTMLInputElement | null>(null);
const avatarPreview = ref<string | null>(props.profile.avatar_path || null);
const coverPreview = ref<string | null>(props.profile.cover_path || null);

watch(
    () => props.profile.avatar_path,
    (v) => {
        avatarPreview.value = v || null;
    }
);
watch(
    () => props.profile.cover_path,
    (v) => {
        coverPreview.value = v || null;
    }
);

const form = useForm({
    name: props.profile.name,
    phone: props.profile.phone || '',
    position_title: props.profile.position_title || '',
    bio: props.profile.bio || '',
});

const initials = computed(() =>
    props.profile.name
        .split(/\s+/)
        .slice(0, 2)
        .map((p) => p[0]?.toUpperCase() || '')
        .join('') || 'AD'
);

const roleLabel = computed(() => {
    switch (props.profile.role) {
        case 'super_admin':
            return 'Super Admin BAPPERIDA';
        case 'admin_kecamatan':
            return 'Admin Kecamatan';
        case 'admin_pekon':
            return 'Admin Pekon / Kelurahan';
        case 'pengelola_sppg':
            return 'Pengelola SPPG (MBG)';
        default:
            return props.profile.role;
    }
});

// ================= INTERACTIVE DRAG & CROP FOTO SAMPUL (AUTO-SAVE) =================
const coverContainerRef = ref<HTMLDivElement | null>(null);
const isEditingCover = ref(false);
const isSavingCover = ref(false);
const coverCropSrc = ref<string | null>(null);
const coverNatW = ref(1200);
const coverNatH = ref(400);
const coverZoom = ref(1);
const coverOffset = ref({ x: 0, y: 0 });
const isDraggingCover = ref(false);
let coverDragStart = { x: 0, y: 0, ox: 0, oy: 0 };

const onCoverSelect = (e: Event) => {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.warning('Format Tidak Didukung', 'Gunakan gambar JPG, PNG, atau WebP.');
        input.value = '';
        return;
    }
    if (file.size > 8 * 1024 * 1024) {
        notify.warning('Ukuran Terlalu Besar', 'Pilih gambar maksimal 8 MB.');
        input.value = '';
        return;
    }
    const url = URL.createObjectURL(file);
    const img = new Image();
    img.onload = () => {
        coverNatW.value = img.naturalWidth || 1200;
        coverNatH.value = img.naturalHeight || 400;
        coverCropSrc.value = url;
        coverZoom.value = 1;
        coverOffset.value = { x: 0, y: 0 };
        isEditingCover.value = true;
    };
    img.src = url;
    input.value = '';
};

const startCoverDrag = (clientX: number, clientY: number) => {
    if (!isEditingCover.value) return;
    isDraggingCover.value = true;
    coverDragStart = {
        x: clientX,
        y: clientY,
        ox: coverOffset.value.x,
        oy: coverOffset.value.y,
    };
    window.addEventListener('mousemove', onCoverMouseMove);
    window.addEventListener('mouseup', stopCoverDrag);
    window.addEventListener('touchmove', onCoverTouchMove, { passive: false });
    window.addEventListener('touchend', stopCoverDrag);
};

const onCoverMouseMove = (ev: MouseEvent) => {
    if (!isDraggingCover.value) return;
    coverOffset.value = {
        x: coverDragStart.ox + (ev.clientX - coverDragStart.x),
        y: coverDragStart.oy + (ev.clientY - coverDragStart.y),
    };
};

const onCoverTouchMove = (ev: TouchEvent) => {
    if (!isDraggingCover.value || !ev.touches[0]) return;
    ev.preventDefault();
    coverOffset.value = {
        x: coverDragStart.ox + (ev.touches[0].clientX - coverDragStart.x),
        y: coverDragStart.oy + (ev.touches[0].clientY - coverDragStart.y),
    };
};

const stopCoverDrag = () => {
    isDraggingCover.value = false;
    window.removeEventListener('mousemove', onCoverMouseMove);
    window.removeEventListener('mouseup', stopCoverDrag);
    window.removeEventListener('touchmove', onCoverTouchMove);
    window.removeEventListener('touchend', stopCoverDrag);
};

const cancelCoverCrop = () => {
    stopCoverDrag();
    isEditingCover.value = false;
    coverCropSrc.value = null;
};

const saveCroppedCover = async () => {
    if (!coverCropSrc.value || !coverContainerRef.value || isSavingCover.value) return;
    isSavingCover.value = true;
    try {
        const rect = coverContainerRef.value.getBoundingClientRect();
        const boxW = rect.width || 900;
        const boxH = rect.height || 224;
        const outW = 1280;
        const outH = Math.round((outW * boxH) / boxW);

        const img = await new Promise<HTMLImageElement>((resolve, reject) => {
            const im = new Image();
            im.onload = () => resolve(im);
            im.onerror = reject;
            im.src = coverCropSrc.value!;
        });

        const baseScale = Math.max(boxW / img.naturalWidth, boxH / img.naturalHeight);
        const drawW = img.naturalWidth * baseScale * coverZoom.value;
        const drawH = img.naturalHeight * baseScale * coverZoom.value;
        const left = (boxW - drawW) / 2 + coverOffset.value.x;
        const top = (boxH - drawH) / 2 + coverOffset.value.y;

        const canvas = document.createElement('canvas');
        canvas.width = outW;
        canvas.height = outH;
        const ctx = canvas.getContext('2d')!;
        ctx.fillStyle = '#024425';
        ctx.fillRect(0, 0, outW, outH);
        const ratio = outW / boxW;
        ctx.drawImage(img, left * ratio, top * ratio, drawW * ratio, drawH * ratio);

        const blob = await new Promise<Blob | null>((resolve) =>
            canvas.toBlob((b) => resolve(b), 'image/jpeg', 0.9)
        );
        if (!blob) throw new Error('Gagal memproses gambar sampul.');

        const file = new File([blob], 'cover_cropped.jpg', { type: 'image/jpeg' });
        router.post(
            '/admin/profil/media',
            { cover_file: file },
            {
                forceFormData: true,
                preserveScroll: true,
                onSuccess: () => {
                    isEditingCover.value = false;
                    coverCropSrc.value = null;
                    notify.success('Foto Sampul Tersimpan', 'Tampilan foto sampul baru langsung diterapkan.');
                },
                onError: (errs: Record<string, string>) => {
                    notify.error('Gagal Menyimpan Sampul', Object.values(errs)[0] || 'Coba ulangi kembali.');
                },
                onFinish: () => {
                    isSavingCover.value = false;
                },
            }
        );
    } catch (err: any) {
        isSavingCover.value = false;
        notify.error('Gagal Memproses', err?.message || 'Gagal memotong foto sampul.');
    }
};

// ================= INTERACTIVE DRAG & CROP FOTO PROFIL (AUTO-SAVE) =================
const isEditingAvatar = ref(false);
const isSavingAvatar = ref(false);
const avatarCropSrc = ref<string | null>(null);
const avatarZoom = ref(1);
const avatarOffset = ref({ x: 0, y: 0 });
const isDraggingAvatar = ref(false);
let avatarDragStart = { x: 0, y: 0, ox: 0, oy: 0 };

const onAvatarSelect = (e: Event) => {
    const input = e.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.warning('Format Tidak Didukung', 'Gunakan gambar JPG, PNG, atau WebP.');
        input.value = '';
        return;
    }
    if (file.size > 6 * 1024 * 1024) {
        notify.warning('Ukuran Terlalu Besar', 'Pilih gambar maksimal 6 MB.');
        input.value = '';
        return;
    }
    avatarCropSrc.value = URL.createObjectURL(file);
    avatarZoom.value = 1;
    avatarOffset.value = { x: 0, y: 0 };
    isEditingAvatar.value = true;
    input.value = '';
};

const startAvatarDrag = (clientX: number, clientY: number) => {
    isDraggingAvatar.value = true;
    avatarDragStart = {
        x: clientX,
        y: clientY,
        ox: avatarOffset.value.x,
        oy: avatarOffset.value.y,
    };
    window.addEventListener('mousemove', onAvatarMouseMove);
    window.addEventListener('mouseup', stopAvatarDrag);
    window.addEventListener('touchmove', onAvatarTouchMove, { passive: false });
    window.addEventListener('touchend', stopAvatarDrag);
};

const onAvatarMouseMove = (ev: MouseEvent) => {
    if (!isDraggingAvatar.value) return;
    avatarOffset.value = {
        x: avatarDragStart.ox + (ev.clientX - avatarDragStart.x),
        y: avatarDragStart.oy + (ev.clientY - avatarDragStart.y),
    };
};

const onAvatarTouchMove = (ev: TouchEvent) => {
    if (!isDraggingAvatar.value || !ev.touches[0]) return;
    ev.preventDefault();
    avatarOffset.value = {
        x: avatarDragStart.ox + (ev.touches[0].clientX - avatarDragStart.x),
        y: avatarDragStart.oy + (ev.touches[0].clientY - avatarDragStart.y),
    };
};

const stopAvatarDrag = () => {
    isDraggingAvatar.value = false;
    window.removeEventListener('mousemove', onAvatarMouseMove);
    window.removeEventListener('mouseup', stopAvatarDrag);
    window.removeEventListener('touchmove', onAvatarTouchMove);
    window.removeEventListener('touchend', stopAvatarDrag);
};

const saveCroppedAvatar = async () => {
    if (!avatarCropSrc.value || isSavingAvatar.value) return;
    isSavingAvatar.value = true;
    try {
        const boxSize = 240;
        const outSize = 400;
        const img = await new Promise<HTMLImageElement>((resolve, reject) => {
            const im = new Image();
            im.onload = () => resolve(im);
            im.onerror = reject;
            im.src = avatarCropSrc.value!;
        });

        const baseScale = Math.max(boxSize / img.naturalWidth, boxSize / img.naturalHeight);
        const drawW = img.naturalWidth * baseScale * avatarZoom.value;
        const drawH = img.naturalHeight * baseScale * avatarZoom.value;
        const left = (boxSize - drawW) / 2 + avatarOffset.value.x;
        const top = (boxSize - drawH) / 2 + avatarOffset.value.y;

        const canvas = document.createElement('canvas');
        canvas.width = outSize;
        canvas.height = outSize;
        const ctx = canvas.getContext('2d')!;
        ctx.fillStyle = '#024425';
        ctx.fillRect(0, 0, outSize, outSize);
        const ratio = outSize / boxSize;
        ctx.drawImage(img, left * ratio, top * ratio, drawW * ratio, drawH * ratio);

        const blob = await new Promise<Blob | null>((resolve) =>
            canvas.toBlob((b) => resolve(b), 'image/jpeg', 0.92)
        );
        if (!blob) throw new Error('Gagal memproses foto profil.');

        const file = new File([blob], 'avatar_cropped.jpg', { type: 'image/jpeg' });
        router.post(
            '/admin/profil/media',
            { avatar_file: file },
            {
                forceFormData: true,
                preserveScroll: true,
                onSuccess: () => {
                    isEditingAvatar.value = false;
                    avatarCropSrc.value = null;
                    notify.success('Foto Profil Tersimpan', 'Foto profil baru langsung diterapkan.');
                },
                onError: (errs: Record<string, string>) => {
                    notify.error('Gagal Menyimpan Foto', Object.values(errs)[0] || 'Coba ulangi kembali.');
                },
                onFinish: () => {
                    isSavingAvatar.value = false;
                },
            }
        );
    } catch (err: any) {
        isSavingAvatar.value = false;
        notify.error('Gagal Memproses', err?.message || 'Gagal memotong foto profil.');
    }
};

onUnmounted(() => {
    stopCoverDrag();
    stopAvatarDrag();
});

const submitProfile = () => {
    if (form.processing) return;
    form.post('/admin/profil', {
        preserveScroll: true,
        onSuccess: () => {
            notify.success('Profil Diperbarui', 'Biodata dan nomor WhatsApp aktif berhasil disimpan.');
        },
        onError: (errs: Record<string, string>) => {
            notify.error('Gagal Menyimpan', Object.values(errs)[0] || 'Periksa kembali isian profil.');
        },
    });
};
</script>

<template>
    <Head title="Profil Akun - BAPPERIDA Kabupaten Pringsewu" />

    <AdminLayout title="Profil Akun" :breadcrumbs="breadcrumbs">
        <div class="space-y-6">
            <!-- Cover & Avatar Card -->
            <section class="bg-white rounded-xl border border-slate-200 shadow-xs overflow-hidden">
                <!-- Cover Photo (Mendukung Drag & Crop Langsung + Auto-Save) -->
                <div
                    ref="coverContainerRef"
                    class="relative h-44 sm:h-56 bg-[#024425] overflow-hidden select-none"
                    :class="isEditingCover ? 'cursor-grab active:cursor-grabbing ring-2 ring-inset ring-emerald-400' : ''"
                    @mousedown="isEditingCover && startCoverDrag($event.clientX, $event.clientY)"
                    @touchstart="isEditingCover && $event.touches[0] && startCoverDrag($event.touches[0].clientX, $event.touches[0].clientY)"
                >
                    <template v-if="isEditingCover && coverCropSrc">
                        <img
                            :src="coverCropSrc"
                            alt="Atur posisi foto sampul"
                            draggable="false"
                            class="absolute top-1/2 left-1/2 max-w-none pointer-events-none"
                            :style="{
                                minWidth: '100%',
                                minHeight: '100%',
                                transform: `translate(-50%, -50%) translate(${coverOffset.x}px, ${coverOffset.y}px) scale(${coverZoom})`,
                            }"
                        />
                        <!-- Overlay Panduan & Kontrol Crop Sampul -->
                        <div
                            class="absolute top-3 left-3 right-3 flex flex-wrap items-center justify-between gap-2 z-20"
                            @mousedown.stop
                            @touchstart.stop
                        >
                            <span class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-slate-950/75 backdrop-blur-xs text-white text-[11px] font-bold border border-white/20">
                                <Move class="w-3.5 h-3.5 text-emerald-300" />
                                <span>Geser (drag) gambar untuk mengatur area foto sampul</span>
                            </span>

                            <div class="flex flex-wrap items-center gap-2">
                                <label class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-slate-950/75 text-white text-[11px] font-bold border border-white/20">
                                    <ZoomIn class="w-3.5 h-3.5 text-emerald-300" />
                                    <input
                                        v-model.number="coverZoom"
                                        type="range"
                                        min="1"
                                        max="2.5"
                                        step="0.05"
                                        class="w-20 accent-emerald-400 cursor-pointer"
                                    />
                                </label>
                                <button
                                    type="button"
                                    :disabled="isSavingCover"
                                    class="inline-flex items-center gap-1 px-3 py-1.5 rounded-lg bg-white/95 hover:bg-white text-slate-800 text-xs font-bold cursor-pointer"
                                    @click="cancelCoverCrop"
                                >
                                    <X class="w-3.5 h-3.5" />
                                    <span>Batal</span>
                                </button>
                                <button
                                    type="button"
                                    :disabled="isSavingCover"
                                    class="inline-flex items-center gap-1.5 px-3.5 py-1.5 rounded-lg bg-[#006c3a] hover:bg-[#024425] text-white text-xs font-bold shadow-md cursor-pointer disabled:opacity-60"
                                    @click="saveCroppedCover"
                                >
                                    <Loader2 v-if="isSavingCover" class="w-3.5 h-3.5 animate-spin" />
                                    <Check v-else class="w-3.5 h-3.5" />
                                    <span>{{ isSavingCover ? 'Menyimpan...' : 'Simpan Sampul' }}</span>
                                </button>
                            </div>
                        </div>
                    </template>

                    <template v-else>
                        <img
                            :src="coverPreview || '/images/backgrounds/modal_header_tapis_gajah.jpg'"
                            alt="Foto Sampul"
                            class="w-full h-full object-cover"
                            :class="coverPreview ? 'opacity-95' : 'opacity-35'"
                        />
                        <div class="absolute inset-0 bg-gradient-to-t from-slate-950/55 via-transparent to-transparent" />

                        <input ref="coverInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onCoverSelect" />
                        <button
                            type="button"
                            class="absolute top-4 right-4 inline-flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-slate-950/60 hover:bg-slate-950/80 backdrop-blur-xs text-white text-xs font-bold border border-white/20 cursor-pointer transition-colors"
                            @click="coverInputRef?.click()"
                        >
                            <ImageIcon class="w-3.5 h-3.5 text-emerald-300" />
                            <span>Ubah Foto Sampul</span>
                        </button>
                    </template>
                </div>

                <!-- Avatar + Summary -->
                <div class="px-5 sm:px-6 pb-6">
                    <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 relative z-10">
                        <div class="flex flex-col sm:flex-row sm:items-end gap-3 sm:gap-5 min-w-0">
                            <!-- Avatar overlap sampul -->
                            <div class="relative group -mt-12 sm:-mt-14 self-start shrink-0">
                                <div class="w-24 h-24 sm:w-28 sm:h-28 rounded-full border-4 border-white shadow-lg bg-[#024425] overflow-hidden flex items-center justify-center text-white text-2xl font-black">
                                    <img v-if="avatarPreview" :src="avatarPreview" alt="Foto Profil" class="w-full h-full object-cover" />
                                    <span v-else>{{ initials }}</span>
                                </div>
                                <input ref="avatarInputRef" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="onAvatarSelect" />
                                <button
                                    type="button"
                                    title="Ubah Foto Profil"
                                    class="absolute bottom-1 right-1 w-8 h-8 rounded-full bg-[#024425] hover:bg-[#006c3a] text-white border-2 border-white flex items-center justify-center shadow-md cursor-pointer transition-colors"
                                    @click="avatarInputRef?.click()"
                                >
                                    <Camera class="w-3.5 h-3.5" />
                                </button>
                            </div>

                            <!-- Identitas di area putih bawah sampul -->
                            <div class="pt-1 sm:pt-3 pb-0.5 space-y-1.5 min-w-0">
                                <h1 class="text-lg sm:text-xl font-extrabold text-slate-900 leading-snug break-words">
                                    {{ profile.name }}
                                </h1>
                                <p class="text-xs text-slate-500 flex flex-col sm:flex-row sm:flex-wrap sm:items-center gap-y-1 sm:gap-x-3">
                                    <span class="inline-flex items-center gap-1.5 break-all">
                                        <Mail class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                        <span>{{ profile.email }}</span>
                                    </span>
                                    <span v-if="profile.district_name" class="inline-flex items-center gap-1.5">
                                        <MapPin class="w-3.5 h-3.5 text-[#006c3a] shrink-0" />
                                        <span>{{ profile.village_name ? `${profile.village_name}, ` : '' }}Kec. {{ profile.district_name }}</span>
                                    </span>
                                </p>
                                <div class="pt-0.5">
                                    <span class="inline-flex items-center gap-1 px-2.5 py-1 rounded bg-emerald-50 text-[#024425] border border-emerald-200 text-[10.5px] font-extrabold uppercase tracking-wide">
                                        <ShieldCheck class="w-3.5 h-3.5 text-[#006c3a]" />
                                        {{ roleLabel }}
                                    </span>
                                </div>
                            </div>
                        </div>

                        <Link
                            href="/admin/pengaturan-akun"
                            class="inline-flex items-center justify-center gap-1.5 px-4 py-2 rounded-lg border border-slate-200 bg-white hover:bg-slate-50 text-xs font-bold text-slate-700 self-start sm:self-end shrink-0"
                        >
                            <Settings class="w-3.5 h-3.5 text-[#006c3a]" />
                            <span>Pengaturan Kata Sandi</span>
                        </Link>
                    </div>
                </div>
            </section>

            <div class="grid grid-cols-1 lg:grid-cols-3 gap-6">
                <!-- Form Edit Biodata -->
                <section class="lg:col-span-2 bg-white rounded-xl border border-slate-200 shadow-xs p-5 sm:p-6">
                    <h2 class="text-sm font-extrabold text-[#024425] pb-3 mb-5 border-b border-slate-100">
                        Perbarui Informasi Profil
                    </h2>

                    <form @submit.prevent="submitProfile" class="space-y-4 text-xs">
                        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                            <div>
                                <label class="block font-bold text-slate-700 mb-1">Nama Lengkap / Nama Unit *</label>
                                <input v-model="form.name" type="text" required class="w-full px-3 py-2.5 rounded-lg border border-slate-300 font-semibold outline-none focus:border-[#006c3a]" />
                            </div>
                            <div>
                                <label class="block font-bold text-slate-700 mb-1">Jabatan / Peran Kedinasan</label>
                                <div class="relative">
                                    <Briefcase class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                    <input v-model="form.position_title" type="text" placeholder="Contoh: Kepala SPPG / Operator Kecamatan" class="w-full pl-9 pr-3 py-2.5 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                                </div>
                            </div>
                            <div>
                                <label class="block font-bold text-slate-700 mb-1">Nomor Telepon / WhatsApp Aktif</label>
                                <div class="relative">
                                    <Phone class="w-3.5 h-3.5 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2" />
                                    <input v-model="form.phone" type="text" placeholder="08xxxxxxxxxx" class="w-full pl-9 pr-3 py-2.5 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                                </div>
                            </div>
                            <div>
                                <label class="block font-bold text-slate-700 mb-1">Email Kedinasan (Read-Only)</label>
                                <input :value="profile.email" type="email" disabled class="w-full px-3 py-2.5 rounded-lg border border-slate-200 bg-slate-100 text-slate-500 font-mono" />
                            </div>
                        </div>

                        <div>
                            <label class="block font-bold text-slate-700 mb-1">Deskripsi Singkat / Catatan Unit</label>
                            <textarea v-model="form.bio" rows="3" placeholder="Tuliskan informasi singkat unit kerja atau tugas Anda..." class="w-full px-3 py-2.5 rounded-lg border border-slate-300 outline-none focus:border-[#006c3a]" />
                        </div>

                        <div class="pt-3 border-t border-slate-100 flex items-center justify-between gap-3">
                            <span class="text-[11px] text-slate-500">
                                Foto profil &amp; foto sampul langsung tersimpan otomatis setelah Anda mengatur posisi crop.
                            </span>
                            <button
                                type="submit"
                                :disabled="form.processing"
                                class="nav-gloss inline-flex items-center gap-1.5 px-5 py-2.5 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer shrink-0"
                            >
                                <Loader2 v-if="form.processing" class="w-3.5 h-3.5 animate-spin" />
                                <Save v-else class="w-3.5 h-3.5" />
                                <span>{{ form.processing ? 'Menyimpan...' : 'Simpan Profil' }}</span>
                            </button>
                        </div>
                    </form>
                </section>

                <!-- Riwayat Aktivitas Akun -->
                <section class="bg-white rounded-xl border border-slate-200 shadow-xs p-5 space-y-4">
                    <h2 class="text-sm font-extrabold text-[#024425] flex items-center gap-2 pb-2.5 border-b border-slate-100">
                        <Clock class="w-4 h-4 text-[#006c3a]" />
                        <span>Aktivitas Terakhir</span>
                    </h2>
                    <ul class="space-y-3 text-xs max-h-[420px] overflow-y-auto pr-1">
                        <li v-for="log in recentLogs" :key="log.id" class="p-2.5 rounded-lg bg-slate-50 border border-slate-200/70 space-y-1">
                            <p class="font-semibold text-slate-800 leading-snug">{{ log.description }}</p>
                            <p class="text-[10.5px] text-slate-500 font-mono">
                                {{ log.created_at.slice(0, 19).replace('T', ' ') }}
                                <span v-if="log.ip_address"> • IP {{ log.ip_address }}</span>
                            </p>
                        </li>
                        <li v-if="recentLogs.length === 0" class="text-center text-slate-400 py-6">
                            Belum ada catatan aktivitas.
                        </li>
                    </ul>
                </section>
            </div>
        </div>

        <!-- MODAL DRAG & CROP FOTO PROFIL BULAT (AUTO-SAVE) -->
        <Teleport to="body">
            <div v-if="isEditingAvatar && avatarCropSrc" class="fixed inset-0 z-[125] bg-slate-950/75 backdrop-blur-xs flex items-center justify-center p-4">
                <div class="bg-white rounded-xl border border-slate-200 shadow-2xl w-full max-w-md overflow-hidden">
                    <div class="relative px-5 py-4 bg-[#024425] text-white flex items-center justify-between overflow-hidden">
                        <img src="/images/backgrounds/modal_header_tapis_gajah.jpg" alt="" class="absolute inset-0 w-full h-full object-cover opacity-25 pointer-events-none" />
                        <div class="relative z-10">
                            <h3 class="text-sm font-extrabold">Atur Posisi Foto Profil</h3>
                            <p class="text-[11px] text-emerald-200">Geser gambar &amp; atur zoom lalu klik Simpan</p>
                        </div>
                        <button type="button" class="relative z-10 p-1 rounded bg-black/25 hover:bg-black/45 text-white cursor-pointer" @click="isEditingAvatar = false">
                            <X class="w-4 h-4" />
                        </button>
                    </div>

                    <div class="p-6 flex flex-col items-center gap-4">
                        <div
                            class="relative w-60 h-60 rounded-full overflow-hidden border-4 border-[#024425] shadow-lg bg-slate-900 select-none cursor-grab active:cursor-grabbing"
                            @mousedown="startAvatarDrag($event.clientX, $event.clientY)"
                            @touchstart="$event.touches[0] && startAvatarDrag($event.touches[0].clientX, $event.touches[0].clientY)"
                        >
                            <img
                                :src="avatarCropSrc"
                                alt="Crop foto profil"
                                draggable="false"
                                class="absolute top-1/2 left-1/2 max-w-none pointer-events-none"
                                :style="{
                                    minWidth: '100%',
                                    minHeight: '100%',
                                    transform: `translate(-50%, -50%) translate(${avatarOffset.x}px, ${avatarOffset.y}px) scale(${avatarZoom})`,
                                }"
                            />
                        </div>

                        <div class="w-full flex items-center gap-3 text-xs text-slate-600">
                            <ZoomIn class="w-4 h-4 text-[#006c3a] shrink-0" />
                            <input
                                v-model.number="avatarZoom"
                                type="range"
                                min="1"
                                max="2.5"
                                step="0.05"
                                class="flex-1 accent-[#024425] cursor-pointer"
                            />
                            <span class="font-mono font-bold text-[#024425] w-10 text-right">{{ Math.round(avatarZoom * 100) }}%</span>
                        </div>
                    </div>

                    <div class="px-5 py-3.5 bg-slate-50 border-t border-slate-200 flex justify-end gap-2">
                        <button type="button" class="px-4 py-2 rounded-lg border border-slate-300 bg-white text-xs font-bold text-slate-700 cursor-pointer" @click="isEditingAvatar = false">
                            Batal
                        </button>
                        <button
                            type="button"
                            :disabled="isSavingAvatar"
                            class="inline-flex items-center gap-1.5 px-5 py-2 rounded-lg bg-[#024425] hover:bg-[#006c3a] text-white text-xs font-bold cursor-pointer disabled:opacity-60"
                            @click="saveCroppedAvatar"
                        >
                            <Loader2 v-if="isSavingAvatar" class="w-3.5 h-3.5 animate-spin" />
                            <Check v-else class="w-3.5 h-3.5" />
                            <span>{{ isSavingAvatar ? 'Menyimpan...' : 'Simpan Foto Profil' }}</span>
                        </button>
                    </div>
                </div>
            </div>
        </Teleport>
    </AdminLayout>
</template>
