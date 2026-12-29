import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../wayfinder'
/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/audit-sppg',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::index
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:19
 * @route '/audit-sppg'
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
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
export const create = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: create.url(options),
    method: 'get',
})

create.definition = {
    methods: ["get","head"],
    url: '/audit-sppg/form',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
create.url = (options?: RouteQueryOptions) => {
    return create.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
create.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: create.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
create.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: create.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
    const createForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: create.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
        createForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: create.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::create
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:65
 * @route '/audit-sppg/form'
 */
        createForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: create.url({
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'HEAD',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'get',
        })
    
    create.form = createForm
/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::store
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:82
 * @route '/audit-sppg/form'
 */
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/audit-sppg/form',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::store
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:82
 * @route '/audit-sppg/form'
 */
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::store
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:82
 * @route '/audit-sppg/form'
 */
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

    /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::store
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:82
 * @route '/audit-sppg/form'
 */
    const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: store.url(options),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::store
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:82
 * @route '/audit-sppg/form'
 */
        storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: store.url(options),
            method: 'post',
        })
    
    store.form = storeForm
/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
 */
export const show = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/audit-sppg/{id}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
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
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
 */
show.get = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
 */
show.head = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show.url(args, options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
 */
    const showForm = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: show.url(args, options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
 */
        showForm.get = (args: { id: string | number } | [id: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: show.url(args, options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Public\SppgAuditPublicController::show
 * @see app/Http/Controllers/Public/SppgAuditPublicController.php:206
 * @route '/audit-sppg/{id}'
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
const auditSppg = {
    index: Object.assign(index, index),
create: Object.assign(create, create),
store: Object.assign(store, store),
show: Object.assign(show, show),
}

export default auditSppg