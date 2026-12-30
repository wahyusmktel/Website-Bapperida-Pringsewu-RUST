<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import { ChevronDown, Search, Check, X } from 'lucide-vue-next';

export interface EmployeeSelectOption {
    id: string;
    name: string;
    nip: string | null;
    rank_grade: string;
    position: string;
    category: string;
}

interface Props {
    modelValue: string;
    employees: EmployeeSelectOption[];
    placeholder?: string;
    required?: boolean;
    subtitleMode?: 'position' | 'rank';
}

const props = withDefaults(defineProps<Props>(), {
    placeholder: '-- Pilih Pegawai dari Data Pokok --',
    required: false,
    subtitleMode: 'position',
});

const emit = defineEmits<{
    (e: 'update:modelValue', value: string): void;
    (e: 'select', employee: EmployeeSelectOption): void;
}>();

const isOpen = ref(false);
const search = ref('');
const containerRef = ref<HTMLElement | null>(null);
const searchInputRef = ref<HTMLInputElement | null>(null);

const selectedEmployee = computed(() =>
    props.employees.find((e) => e.id === props.modelValue) || null,
);

const filteredEmployees = computed(() => {
    const q = search.value.trim().toLowerCase();
    if (!q) return props.employees;
    return props.employees.filter(
        (e) =>
            e.name.toLowerCase().includes(q) ||
            (e.nip || '').toLowerCase().includes(q) ||
            e.position.toLowerCase().includes(q) ||
            e.rank_grade.toLowerCase().includes(q),
    );
});

const toggleOpen = async () => {
    isOpen.value = !isOpen.value;
    if (isOpen.value) {
        search.value = '';
        await nextTick();
        searchInputRef.value?.focus();
    }
};

const choose = (emp: EmployeeSelectOption) => {
    emit('update:modelValue', emp.id);
    emit('select', emp);
    isOpen.value = false;
    search.value = '';
};

const handleOutsideClick = (event: MouseEvent) => {
    if (!containerRef.value) return;
    if (!containerRef.value.contains(event.target as Node)) {
        isOpen.value = false;
    }
};

const handleKeydown = (event: KeyboardEvent) => {
    if (event.key === 'Escape' && isOpen.value) {
        isOpen.value = false;
    }
};

onMounted(() => {
    document.addEventListener('mousedown', handleOutsideClick);
    document.addEventListener('keydown', handleKeydown);
});

onUnmounted(() => {
    document.removeEventListener('mousedown', handleOutsideClick);
    document.removeEventListener('keydown', handleKeydown);
});
</script>

<template>
    <div ref="containerRef" class="relative w-full">
        <!-- Hidden native input for HTML5 required validation -->
        <input
            v-if="required"
            type="text"
            :value="modelValue"
            required
            tabindex="-1"
            aria-hidden="true"
            class="sr-only"
            @invalid.prevent="toggleOpen"
        />

        <!-- Trigger Button -->
        <button
            type="button"
            @click="toggleOpen"
            class="w-full flex items-center justify-between gap-2 px-3 py-2.5 rounded-md border bg-white text-left text-xs transition-colors cursor-pointer outline-none"
            :class="
                isOpen
                    ? 'border-[#006c3a] ring-2 ring-[#006c3a]/15'
                    : 'border-emerald-300 hover:border-[#006c3a]'
            "
        >
            <span v-if="selectedEmployee" class="truncate font-semibold text-slate-800">
                {{ selectedEmployee.name }}
                <span class="font-normal text-slate-500">
                    — {{ subtitleMode === 'rank' ? selectedEmployee.rank_grade : selectedEmployee.position }}
                </span>
                <span v-if="selectedEmployee.nip" class="font-mono text-[11px] text-[#006c3a] ml-1">
                    (NIP. {{ selectedEmployee.nip }})
                </span>
            </span>
            <span v-else class="truncate text-slate-400 font-medium">
                {{ placeholder }}
            </span>
            <ChevronDown
                class="w-4 h-4 text-slate-500 shrink-0 transition-transform duration-150"
                :class="{ 'rotate-180 text-[#006c3a]': isOpen }"
            />
        </button>

        <!-- Dropdown Panel with Search Input Inside -->
        <div
            v-if="isOpen"
            class="absolute z-50 mt-1 w-full rounded-md border border-slate-200 bg-white shadow-xl overflow-hidden"
        >
            <!-- Search Box Inside Select -->
            <div class="p-2 border-b border-slate-100 bg-slate-50/80">
                <div class="relative">
                    <Search class="w-3.5 h-3.5 text-slate-400 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                    <input
                        ref="searchInputRef"
                        v-model="search"
                        type="text"
                        placeholder="Ketik nama, NIP, pangkat, atau jabatan pegawai..."
                        class="w-full pl-8 pr-7 py-2 rounded-sm border border-slate-200 bg-white text-xs text-slate-800 placeholder:text-slate-400 outline-none focus:border-[#006c3a]"
                    />
                    <button
                        v-if="search"
                        type="button"
                        class="absolute right-2 top-1/2 -translate-y-1/2 text-slate-400 hover:text-slate-600 cursor-pointer"
                        @click="search = ''"
                    >
                        <X class="w-3.5 h-3.5" />
                    </button>
                </div>
            </div>

            <!-- Options List -->
            <ul class="max-h-60 overflow-y-auto divide-y divide-slate-50 py-1">
                <li
                    v-for="emp in filteredEmployees"
                    :key="emp.id"
                    @click="choose(emp)"
                    class="px-3 py-2 flex items-start justify-between gap-2 text-xs cursor-pointer transition-colors"
                    :class="
                        emp.id === modelValue
                            ? 'bg-emerald-50 text-[#024425]'
                            : 'hover:bg-slate-50 text-slate-800'
                    "
                >
                    <div class="min-w-0">
                        <div class="font-bold truncate">
                            {{ emp.name }}
                        </div>
                        <div class="text-[11px] text-slate-500 flex flex-wrap items-center gap-x-1.5">
                            <span>{{ emp.position }}</span>
                            <span>•</span>
                            <span class="font-mono text-[#024425]">{{ emp.rank_grade }}</span>
                            <template v-if="emp.nip">
                                <span>•</span>
                                <span class="font-mono text-slate-600">NIP. {{ emp.nip }}</span>
                            </template>
                        </div>
                    </div>
                    <Check v-if="emp.id === modelValue" class="w-4 h-4 text-[#006c3a] shrink-0 mt-0.5" />
                </li>
                <li v-if="filteredEmployees.length === 0" class="px-3 py-4 text-center text-xs text-slate-400">
                    Pegawai "{{ search }}" tidak ditemukan pada data pokok.
                </li>
            </ul>
        </div>
    </div>
</template>
