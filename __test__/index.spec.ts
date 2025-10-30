import test from 'ava'

import { Cache } from '../index'

// TODO pm2 cache test too

test('Cache init', (t) => {
  const cache = Cache.withInMemoryCache()
  t.not(cache, null)
})

test('Cache get empty', (t) => {
  const cache = Cache.withInMemoryCache()
  t.is(cache.get('pepa'), null)
})

// TODO set with ttl
// TODO set complex obj

test('Cache set', (t) => {
  const cache = Cache.withInMemoryCache()
  const key = 'pepa'
  const value = 'value'

  cache.set(key, value)
  t.is(cache.get(key), value)
})

test('Cache set rewrite', (t) => {
  const cache = Cache.withInMemoryCache()
  const key = 'pepa'
  const value = 'value'
  const new_value = 'value'

  t.is(cache.set(key, value, 1000), false)
  t.is(cache.get(key), value)
  t.is(cache.set(key, new_value, 1000), true)
  t.is(cache.get(key), new_value)
})
