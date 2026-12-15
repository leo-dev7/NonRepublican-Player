const { spawn } = require('child_process')
const path = require('path')
const os = require('os')

const home = os.homedir()
const nodeBin = 'C:\\nvm4w\\nodejs'
const cargoBin = path.join(home, '.cargo', 'bin')
const mingwBin = path.join(home, 'scoop', 'apps', 'mingw', 'current', 'bin')

const env = { ...process.env }
const delimiter = path.delimiter

// Prepend node, cargo and mingw to PATH so all binaries are always found
env.PATH = `${nodeBin}${delimiter}${cargoBin}${delimiter}${mingwBin}${delimiter}${env.PATH || ''}`
env.Path = env.PATH
env.CARGO_TARGET_DIR = 'C:\\Users\\leo\\Documents\\Projeto\\target'

const args = process.argv.slice(2)
const tauriBin = path.join(
  __dirname,
  '..',
  'node_modules',
  '.bin',
  process.platform === 'win32' ? 'tauri.cmd' : 'tauri'
)

// Wrap command in quotes to handle directory names with spaces and parentheses
const cmd = `"${tauriBin}" ${args.join(' ')}`
const child = spawn(cmd, { stdio: 'inherit', env, shell: true })

child.on('exit', (code) => {
  process.exit(code || 0)
})

