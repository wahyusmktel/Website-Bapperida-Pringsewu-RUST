<script setup lang="ts">
import { ref } from 'vue';
import { Camera, CheckCircle2, Loader2, Eye, Trash2, AlertCircle } from 'lucide-vue-next';
import { notify } from '@/lib/toast';

const props = defineProps<{
    code: string;
    modelValue?: string;
    disabled?: boolean;
}>();

const emit = defineEmits<{
    (e: 'update:modelValue', value: string): void;
}>();

const isUploading = ref(false);
const showPreview = ref(false);
const fileInputRef = ref<HTMLInputElement | null>(null);

const getCsrfToken = (): string => {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
};

const handleFileChange = async (event: Event) => {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;

    if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
        notify.warning('Format Tidak Didukung', 'Gunakan foto JPG, PNG, atau WebP.');
        input.value = '';
        return;
    }
    if (file.size > 4 * 1024 * 1024) {
        notify.warning('Ukuran Terlalu Besar', 'Maksimal ukuran foto dokumentasi adalah 4 MB.');
        input.value = '';
        return;
    }

    isUploading.value = true;
    try {
        const fd = new FormData();
        fd.append('photo_file', file);
        const res = await fetch('/admin/audit-sppg/upload-evidence', {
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
            const err = await res.json().catch(() => ({}));
            throw new Error(err?.message || 'Gagal mengunggah foto dokumentasi.');
        }
        const data = await res.json();
        if (data?.url) {
            emit('update:modelValue', data.url);
            notify.success(`Foto Indikator ${props.code} Terunggah`, 'Dokumentasi berhasil disimpan.');
        }
    } catch (e: any) {
        notify.error('Gagal Unggah Foto', e?.message || 'Periksa ukuran dan format file.');
    } finally {
        isUploading.value = false;
        input.value = '';
    }
};
</script>

<template>
    <div class="pt-2 mt-2 border-t border-slate-200/80">
        <div class="flex items-center justify-between gap-2">
            <span class="text-[10px] font-bold text-slate-600 inline-flex items-center gap-1">
                <Camera class="w-3 h-3 text-[#006c3a]" />
                <span>Foto Dokumentasi Indikator {{ code }} *</span>
            </span>
            <span
                v-if="modelValue"
                class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-emerald-50 text-emerald-700 border border-emerald-200 text-[9.5px] font-bold"
            >
                <CheckCircle2 class="w-2.5 h-2.5" />
                <span>Terunggah</span>
            </span>
            <span
                v-else
                class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded bg-rose-50 text-rose-700 border border-rose-200 text-[9.5px] font-bold"
            >
                <AlertCircle class="w-2.5 h-2.5" />
                <span>Wajib Foto</span>
            </span>
        </div>

        <div class="mt-1.5 flex items-center gap-2">
            <input
                ref="fileInputRef"
                type="file"
                accept="image/jpeg,image/png,image/webp"
                class="hidden"
                :disabled="disabled || isUploading"
                @change="handleFileChange"
            />

            <div v-if="modelValue" class="relative group w-12 h-12 rounded-md overflow-hidden border border-slate-300 shrink-0 bg-white">
                <img :src="modelValue" :alt="`Dokumentasi ${code}`" class="w-full h-full object-cover" />
                <button
                    type="button"
                    title="Lihat foto lebih besar"
                    class="absolute inset-0 bg-black/45 opacity-0 group-hover:opacity-100 flex items-center justify-center text-white transition-opacity cursor-pointer"
                    @click="showPreview = true"
                >
                    <Eye class="w-4 h-4" />
                </button>
            </div>

            <div class="flex flex-wrap items-center gap-1.5 flex-1">
                <button
                    v-if="!disabled"
                    type="button"
                    :disabled="isUploading"
                    class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-md border border-slate-300 bg-white hover:bg-emerald-50 hover:border-[#006c3a] text-[10.5px] font-bold text-slate-700 hover:text-[#024425] transition-colors cursor-pointer disabled:opacity-50"
                    @click="fileInputRef?.click()"
                >
                    <Loader2 v-if="isUploading" class="w-3 h-3 animate-spin text-[#006c3a]" />
                    <Camera v-else class="w-3 h-3 text-[#006c3a]" />
                    <span>{{ isUploading ? 'Mengunggah...' : modelValue ? 'Ganti Foto' : 'Unggah Foto (JPG/PNG/WebP)' }}</span>
                </button>
                <button
                    v-if="modelValue"
                    type="button"
                    class="inline-flex items-center gap-1 px-2 py-1.5 rounded-md border border-slate-200 bg-white hover:bg-slate-50 text-[10.5px] font-semibold text-slate-600 cursor-pointer"
                    @click="showPreview = true"
                >
                    <Eye class="w-3 h-3" />
                    <span>Lihat</span>
                </button>
                <button
                    v-if="modelValue && !disabled"
                    type="button"
                    title="Hapus foto"
                    class="p-1.5 rounded-md border border-rose-200 text-rose-600 hover:bg-rose-50 cursor-pointer"
                    @click="emit('update:modelValue', '')"
                >
                    <Trash2 class="w-3 h-3" />
                </button>
            </div>
        </div>

        <Teleport to="body">
            <div
                v-if="showPreview && modelValue"
                class="fixed inset-0 z-[130] bg-slate-950/85 backdrop-blur-xs flex items-center justify-center p-4"
                @click.self="showPreview = false"
            >
                <div class="relative max-w-3xl w-full bg-white rounded-xl overflow-hidden shadow-2xl">
                    <div class="px-4 py-3 bg-[#024425] text-white flex items-center justify-between text-xs font-bold">
                        <span>Preview Foto Dokumentasi — Indikator {{ code }}</span>
                        <button type="button" class="px-2 py-1 rounded bg-black/30 hover:bg-black/50 cursor-pointer" @click="showPreview = false">Tutup</button>
                    </div>
                    <div class="p-3 bg-slate-900 flex items-center justify-center max-h-[80vh]">
                        <img :src="modelValue" :alt="`Dokumentasi ${code}`" class="max-h-[75vh] w-auto object-contain rounded" />
                    </div>
                </div>
            </div>
        </Teleport>
    </div>
</template>
