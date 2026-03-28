import test from 'ava'

import { Cache } from '../index'
import { v4 as uuidV4 } from 'uuid'

// TODO pm2 cache test too

const sleep = async (duration: number) => {
  return await new Promise((resolve) => setTimeout(resolve, duration))
}

let index = 1

const syncToken = () => {
  let id = `com.pepa${index}`
  // let id =  `com.solar`;
  index += 1
  return id
}

test('Memory cache init', (t) => {
  const cache = Cache.withInMemoryCache(null)
  t.not(cache, null)
})

test('Memory cache get empty', (t) => {
  const cache = Cache.withInMemoryCache(null)
  t.is(cache.get('pepa'), null)
})

// TODO set with ttl

test('Memory cache set', (t) => {
  const cache = Cache.withInMemoryCache(null)
  const key = 'pepa'
  const value = 'value'

  cache.set(key, value, 10000)
  t.is(cache.get(key), value)
})

test('Memory cache set rewrite', (t) => {
  const cache = Cache.withInMemoryCache(null)
  const key = 'pepa'
  const value = 'value'
  const new_value = 'value'

  t.is(cache.set(key, value, 1000), false)
  t.is(cache.get(key), value)
  t.is(cache.set(key, new_value, 1000), true)
  t.is(cache.get(key), new_value)
})

test('Interprocess cache init', (t) => {
  const cache = Cache.withSharedCache(null, syncToken(), '1')
  t.not(cache, null)
})

test('Interprocess cache get empty', (t) => {
  const cache = Cache.withSharedCache(null, syncToken(), '1')
  t.is(cache.get('pepa'), null)
})

// TODO set with ttl

test('Interprocess cache set', (t) => {
  const cache = Cache.withSharedCache(null, syncToken(), '1')
  const key = 'pepa'
  const value = 'value'

  cache.set(key, value, 10000)
  t.is(cache.get(key), value)
})

test('Interprocess cache set rewrite', (t) => {
  const cache = Cache.withSharedCache(null, syncToken(), '1')
  const key = 'pepa'
  const value = 'value'
  const new_value = 'value'

  t.is(cache.set(key, value, 1000), false)
  t.is(cache.get(key), value)
  t.is(cache.set(key, new_value, 1000), true)
  t.is(cache.get(key), new_value)
})

test('Interprocess share state between nodes', async (t) => {
  const token = syncToken()
  const cache1 = Cache.withSharedCache(null, token, '1')
  const cache2 = Cache.withSharedCache(null, token, '2')
  const key = 'pepa'
  const value = 'value'
  const new_value = 'value'

  t.is(cache1.set(key, value, 10000), false)
  await sleep(500)
  t.is(cache2.get(key), value)

  t.is(cache2.set(key, new_value, 1000), true)
  await sleep(500)
  t.is(cache1.get(key), new_value)
})
