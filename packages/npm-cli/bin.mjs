#!/usr/bin/env node
import {spawn} from 'node:child_process'
import {binary} from './index.mjs'
const child=spawn(binary(),process.argv.slice(2),{stdio:'inherit'})
child.on('error',()=>{console.error('CTP executable unavailable. Set CTP_BIN to a local binary.');process.exitCode=1})
child.on('exit',code=>{process.exitCode=code??1})
