import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../wayfinder'
/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/admin/sppg-audits',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::index
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:17
 * @route '/admin/sppg-audits'
 */
        indexForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    index.form = indexForm
/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
export const show = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/admin/sppg-audits/{id}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
show.url = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { id: args }
    }

    
    if (Array.isArray(args)) {
        args = {
                    id: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        id: args.id,
                }

    return show.definition.url
            .replace('{id}', parsedArgs.id.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
show.get = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
show.head = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show.url(args, options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
    const showForm = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: show.url(args, options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
        showForm.get = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::show
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:80
 * @route '/admin/sppg-audits/{id}'
 */
        showForm.head = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    show.form = showForm
/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::toggle
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:92
 * @route '/admin/sppg-audits/{id}/toggle-verify'
 */
export const toggle = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: toggle.url(args, options),
    method: 'patch',
})

toggle.definition = {
    methods: ["patch"],
    url: '/admin/sppg-audits/{id}/toggle-verify',
} satisfies RouteDefinition<["patch"]>

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::toggle
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:92
 * @route '/admin/sppg-audits/{id}/toggle-verify'
 */
toggle.url = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { id: args }
    }

    
    if (Array.isArray(args)) {
        args = {
                    id: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        id: args.id,
                }

    return toggle.definition.url
            .replace('{id}', parsedArgs.id.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::toggle
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:92
 * @route '/admin/sppg-audits/{id}/toggle-verify'
 */
toggle.patch = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: toggle.url(args, options),
    method: 'patch',
})

    /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::toggle
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:92
 * @route '/admin/sppg-audits/{id}/toggle-verify'
 */
    const toggleForm = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: toggle.url(args, {
                    [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                        _method: 'PATCH',
                        ...(options?.query ?? options?.mergeQuery ?? {}),
                    }
                }),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::toggle
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:92
 * @route '/admin/sppg-audits/{id}/toggle-verify'
 */
        toggleForm.patch = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: toggle.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'PATCH',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'post',
        })
    
    toggle.form = toggleForm
/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::destroy
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:104
 * @route '/admin/sppg-audits/{id}'
 */
export const destroy = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/admin/sppg-audits/{id}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::destroy
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:104
 * @route '/admin/sppg-audits/{id}'
 */
destroy.url = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { id: args }
    }

    
    if (Array.isArray(args)) {
        args = {
                    id: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        id: args.id,
                }

    return destroy.definition.url
            .replace('{id}', parsedArgs.id.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::destroy
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:104
 * @route '/admin/sppg-audits/{id}'
 */
destroy.delete = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

    /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::destroy
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:104
 * @route '/admin/sppg-audits/{id}'
 */
    const destroyForm = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: destroy.url(args, {
                    [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                        _method: 'DELETE',
                        ...(options?.query ?? options?.mergeQuery ?? {}),
                    }
                }),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Admin\SppgAuditAdminController::destroy
 * @see app/Http/Controllers/Admin/SppgAuditAdminController.php:104
 * @route '/admin/sppg-audits/{id}'
 */
        destroyForm.delete = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: destroy.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'DELETE',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'post',
        })
    
    destroy.form = destroyForm
const sppgAudits = {
    index: Object.assign(index, index),
show: Object.assign(show, show),
toggle: Object.assign(toggle, toggle),
destroy: Object.assign(destroy, destroy),
}

export default sppgAudits