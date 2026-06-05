import { invoke } from '@tauri-apps/api/core'

export async function getAllProducts() {
  return await invoke('get_all_products')
}

export async function createProduct(product) {
  return await invoke('create_product', { product })
}

export async function updateProduct(id, product) {
  return await invoke('update_product', { id, product })
}

export async function deleteProduct(id) {
  return await invoke('delete_product', { id })
}

export async function getAllCategories() {
  return await invoke('get_all_categories')
}

export async function createCategory(category) {
  return await invoke('create_category', { category })
}

export async function deleteCategory(id) {
  return await invoke('delete_category', { id })
}

export async function updateCategory(id, category) {
  return await invoke('update_category', { id, category })
}

export async function generateCategoryCode() {
  return await invoke('generate_category_code')
}

export async function getAllInventory() {
  return await invoke('get_all_inventory')
}

export async function getInventoryAlerts() {
  return await invoke('get_inventory_alerts')
}

export async function createTransaction(transaction) {
  return await invoke('create_transaction', { transaction })
}

export async function getAllTransactions() {
  return await invoke('get_all_transactions')
}

export async function getProductStock(productId) {
  return await invoke('get_product_stock', { productId })
}

export async function getAllUnits() {
  return await invoke('get_all_units')
}

export async function createUnit(unit) {
  return await invoke('create_unit', { unit })
}

export async function updateUnit(id, unit) {
  return await invoke('update_unit', { id, unit })
}

export async function deleteUnit(id) {
  return await invoke('delete_unit', { id })
}

export async function generateUnitCode() {
  return await invoke('generate_unit_code')
}

export async function getAllStorageLocations() {
  return await invoke('get_all_storage_locations')
}

export async function getStorageLocationTree() {
  return await invoke('get_storage_location_tree')
}

export async function createStorageLocation(location) {
  return await invoke('create_storage_location', { location })
}

export async function updateStorageLocation(id, location) {
  return await invoke('update_storage_location', { id, location })
}

export async function deleteStorageLocation(id) {
  return await invoke('delete_storage_location', { id })
}

export async function generateLocationCode(locationType) {
  return await invoke('generate_location_code', { locationType })
}

export async function getCurrentDbPath() {
  return await invoke('get_current_db_path')
}

export async function backupDatabase(backupPath) {
  return await invoke('backup_database', { backupPath })
}

export async function changeDbPath(newDir) {
  return await invoke('change_db_path', { newDir })
}

export async function restoreDatabase(restorePath) {
  return await invoke('restore_database', { restorePath })
}

export async function seedTestData() {
  return await invoke('seed_test_data')
}

export async function getAppSettings() {
  return await invoke('get_app_settings')
}

export async function updateAppSettings(settings) {
  return await invoke('update_app_settings', { settings })
}

export async function getAllUsers() {
  return await invoke('get_all_users')
}

export async function createUser(user) {
  return await invoke('create_user', { user })
}

export async function updateUser(id, user) {
  return await invoke('update_user', { id, user })
}

export async function deleteUser(id) {
  return await invoke('delete_user', { id })
}

export async function authLogin(username, password) {
  return await invoke('login', { username, password })
}