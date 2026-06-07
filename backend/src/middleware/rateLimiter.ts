import rateLimit, { Store, MemoryStore } from 'express-rate-limit'
import { Request } from 'express'
import { redis } from '../lib/redis'

// Shared key extractor — handles IPv4/IPv6 and proxied requests
function getClientKey(req: Request): string {
  const ip = (req.headers['x-forwarded-for'] as string)?.split(',')[0]?.trim()
    || req.socket.remoteAddress
    || 'unknown'
  return ip.replace(/^::ffff:/, '')
}

class DynamicStore implements Store {
  localKeys = true
  private redisStore?: any
  private memoryStore: MemoryStore

  constructor() {
    this.memoryStore = new MemoryStore()
    try {
      const { RedisStore } = require('rate-limit-redis')
      this.redisStore = new RedisStore({
        sendCommand: async (...args: string[]) => {
          return await (redis as any).call(...args)
        },
      })
    } catch (err) {
      console.warn('[RedisStore Init Error] Using MemoryStore fallback:', err)
    }
  }

  init(options: any) {
    this.memoryStore.init(options)
    if (this.redisStore) {
      try {
        this.redisStore.init(options)
      } catch (err) {
        console.warn('[RedisStore Init] failed:', err)
      }
    }
  }

  async increment(key: string) {
    if (redis.status === 'ready' && this.redisStore) {
      try {
        return await this.redisStore.increment(key)
      } catch (err) {
        console.warn('[RedisStore Increment Error] falling back to MemoryStore:', err)
      }
    }
    return await this.memoryStore.increment(key)
  }

  async decrement(key: string) {
    if (redis.status === 'ready' && this.redisStore) {
      try {
        await this.redisStore.decrement(key)
        return
      } catch (err) {
        console.warn('[RedisStore Decrement Error]:', err)
      }
    }
    await this.memoryStore.decrement(key)
  }

  async resetKey(key: string) {
    if (redis.status === 'ready' && this.redisStore) {
      try {
        await this.redisStore.resetKey(key)
        return
      } catch (err) {
        console.warn('[RedisStore ResetKey Error]:', err)
      }
    }
    await this.memoryStore.resetKey(key)
  }

  async resetAll() {
    if (this.redisStore) {
      try {
        await this.redisStore.resetAll?.()
      } catch {}
    }
    await this.memoryStore.resetAll()
  }
}

const store = new DynamicStore()

const isDev = process.env.NODE_ENV !== 'production'

// In development, skip all rate limiting
const skipInDev = () => isDev

// ── Auth endpoints (login / register) ────────────────────────────────────────
export const authLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 200,
  message: { error: 'محاولات كثيرة جداً، حاول بعد 15 دقيقة' },
  keyGenerator: getClientKey,
  store,
  skip: skipInDev,
  standardHeaders: true,
  legacyHeaders: false,
})

// ── Login — stricter to stop brute-force ─────────────────────────────────────
export const loginLimiter = rateLimit({
  windowMs: 15 * 60 * 1000,
  max: 100,
  message: { error: 'محاولات تسجيل دخول كثيرة، حاول بعد 15 دقيقة' },
  keyGenerator: getClientKey,
  store,
  skip: skipInDev,
  standardHeaders: true,
  legacyHeaders: false,
})

// ── OTP / forgot password ─────────────────────────────────────────────────────
export const otpLimiter = rateLimit({
  windowMs: 60 * 60 * 1000,
  max: 10,
  message: { error: 'تجاوزت الحد المسموح لطلبات OTP، حاول بعد ساعة' },
  keyGenerator: getClientKey,
  store,
  skip: skipInDev,
  standardHeaders: true,
  legacyHeaders: false,
})

// ── General API ───────────────────────────────────────────────────────────────
export const apiLimiter = rateLimit({
  windowMs: 60 * 1000,
  max: 120,
  message: { error: 'طلبات كثيرة جداً، أبطئ قليلاً' },
  keyGenerator: getClientKey,
  store,
  skip: skipInDev,
  standardHeaders: true,
  legacyHeaders: false,
})

// ── AI endpoint — cost control ────────────────────────────────────────────────
export const aiLimiter = rateLimit({
  windowMs: 24 * 60 * 60 * 1000,
  max: 20,
  message: { error: 'DAILY_LIMIT_REACHED' },
  keyGenerator: (req: any) => req.userId || getClientKey(req),
  store,
  skip: skipInDev,
  standardHeaders: true,
  legacyHeaders: false,
})

// ── File uploads ──────────────────────────────────────────────────────────────
export const uploadLimiter = rateLimit({
  windowMs: 60 * 60 * 1000,
  max: 50,
  message: { error: 'تجاوزت حد الرفع، حاول بعد ساعة' },
  keyGenerator: getClientKey,
  store,
  skip: skipInDev,
  standardHeaders: true,
  legacyHeaders: false,
})
