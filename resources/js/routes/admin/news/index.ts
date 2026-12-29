import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../wayfinder'
/**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/admin/news',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
 */
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
 */
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})
/**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
 */
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

    /**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
 */
    const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
        action: index.url(options),
        method: 'get',
    })

            /**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
 */
        indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
            action: index.url(options),
            method: 'get',
        })
            /**
* @see \App\Http\Controllers\Admin\NewsController::index
 * @see app/Http/Controllers/Admin/NewsController.php:23
 * @route '/admin/news'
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
* @see \App\Http\Controllers\Admin\NewsController::store
 * @see app/Http/Controllers/Admin/NewsController.php:71
 * @route '/admin/news'
 */
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/admin/news',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\Admin\NewsController::store
 * @see app/Http/Controllers/Admin/NewsController.php:71
 * @route '/admin/news'
 */
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\NewsController::store
 * @see app/Http/Controllers/Admin/NewsController.php:71
 * @route '/admin/news'
 */
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

    /**
* @see \App\Http\Controllers\Admin\NewsController::store
 * @see app/Http/Controllers/Admin/NewsController.php:71
 * @route '/admin/news'
 */
    const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: store.url(options),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Admin\NewsController::store
 * @see app/Http/Controllers/Admin/NewsController.php:71
 * @route '/admin/news'
 */
        storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: store.url(options),
            method: 'post',
        })
    
    store.form = storeForm
/**
* @see \App\Http\Controllers\Admin\NewsController::update
 * @see app/Http/Controllers/Admin/NewsController.php:119
 * @route '/admin/news/{article}'
 */
export const update = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put"],
    url: '/admin/news/{article}',
} satisfies RouteDefinition<["put"]>

/**
* @see \App\Http\Controllers\Admin\NewsController::update
 * @see app/Http/Controllers/Admin/NewsController.php:119
 * @route '/admin/news/{article}'
 */
update.url = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { article: args }
    }

            if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
            args = { article: args.id }
        }
    
    if (Array.isArray(args)) {
        args = {
                    article: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        article: typeof args.article === 'object'
                ? args.article.id
                : args.article,
                }

    return update.definition.url
            .replace('{article}', parsedArgs.article.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\NewsController::update
 * @see app/Http/Controllers/Admin/NewsController.php:119
 * @route '/admin/news/{article}'
 */
update.put = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

    /**
* @see \App\Http\Controllers\Admin\NewsController::update
 * @see app/Http/Controllers/Admin/NewsController.php:119
 * @route '/admin/news/{article}'
 */
    const updateForm = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: update.url(args, {
                    [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                        _method: 'PUT',
                        ...(options?.query ?? options?.mergeQuery ?? {}),
                    }
                }),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Admin\NewsController::update
 * @see app/Http/Controllers/Admin/NewsController.php:119
 * @route '/admin/news/{article}'
 */
        updateForm.put = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: update.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'PUT',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'post',
        })
    
    update.form = updateForm
/**
* @see \App\Http\Controllers\Admin\NewsController::destroy
 * @see app/Http/Controllers/Admin/NewsController.php:164
 * @route '/admin/news/{article}'
 */
export const destroy = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/admin/news/{article}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\Admin\NewsController::destroy
 * @see app/Http/Controllers/Admin/NewsController.php:164
 * @route '/admin/news/{article}'
 */
destroy.url = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { article: args }
    }

            if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
            args = { article: args.id }
        }
    
    if (Array.isArray(args)) {
        args = {
                    article: args[0],
                }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
                        article: typeof args.article === 'object'
                ? args.article.id
                : args.article,
                }

    return destroy.definition.url
            .replace('{article}', parsedArgs.article.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\Admin\NewsController::destroy
 * @see app/Http/Controllers/Admin/NewsController.php:164
 * @route '/admin/news/{article}'
 */
destroy.delete = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

    /**
* @see \App\Http\Controllers\Admin\NewsController::destroy
 * @see app/Http/Controllers/Admin/NewsController.php:164
 * @route '/admin/news/{article}'
 */
    const destroyForm = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
        action: destroy.url(args, {
                    [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                        _method: 'DELETE',
                        ...(options?.query ?? options?.mergeQuery ?? {}),
                    }
                }),
        method: 'post',
    })

            /**
* @see \App\Http\Controllers\Admin\NewsController::destroy
 * @see app/Http/Controllers/Admin/NewsController.php:164
 * @route '/admin/news/{article}'
 */
        destroyForm.delete = (args: { article: string | { id: string } } | [article: string | { id: string } ] | string | { id: string }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
            action: destroy.url(args, {
                        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
                            _method: 'DELETE',
                            ...(options?.query ?? options?.mergeQuery ?? {}),
                        }
                    }),
            method: 'post',
        })
    
    destroy.form = destroyForm
const news = {
    index: Object.assign(index, index),
store: Object.assign(store, store),
update: Object.assign(update, update),
destroy: Object.assign(destroy, destroy),
}

export default news