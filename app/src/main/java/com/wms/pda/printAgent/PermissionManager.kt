package com.wms.pda.printAgent

import android.Manifest
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.appcompat.app.AlertDialog
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

/**
 * PermissionManager - Handles Bluetooth permissions for different Android versions
 * 
 * This class manages Bluetooth permission requests based on Android SDK version:
 * - Android 12+ (SDK 31+): BLUETOOTH_CONNECT, BLUETOOTH_SCAN
 * - Android 11 and below: BLUETOOTH, BLUETOOTH_ADMIN
 */
class PermissionManager(private val activity: Activity) {
    
    companion object {
        const val BLUETOOTH_PERMISSION_REQUEST_CODE = 1001
    }
    
    /**
     * Callback interface for permission results
     */
    interface PermissionCallback {
        fun onPermissionsGranted()
        fun onPermissionsDenied(deniedPermissions: List<String>)
    }
    
    private var permissionCallback: PermissionCallback? = null
    
    /**
     * Sets the callback for permission results
     */
    fun setPermissionCallback(callback: PermissionCallback) {
        this.permissionCallback = callback
    }
    
    /**
     * Detects Android version and requests appropriate Bluetooth permissions
     * Requirements: 5.1, 5.2, 5.3
     */
    fun requestBluetoothPermissions() {
        val permissions = getRequiredBluetoothPermissions()
        val missingPermissions = getMissingPermissions(permissions)
        
        if (missingPermissions.isNotEmpty()) {
            ActivityCompat.requestPermissions(
                activity,
                missingPermissions.toTypedArray(),
                BLUETOOTH_PERMISSION_REQUEST_CODE
            )
        }
    }
    
    /**
     * Shows explanation dialog before requesting permissions
     * Requirements: 5.4
     */
    fun showPermissionExplanationDialog() {
        AlertDialog.Builder(activity)
            .setTitle("藍芽權限需求")
            .setMessage(
                "此應用需要藍芽權限以連接標籤機進行列印操作。\n\n" +
                "請授予以下權限：\n" +
                if (isAndroid12OrAbove()) {
                    "• 藍芽連接權限\n• 藍芽掃描權限"
                } else {
                    "• 藍芽權限\n• 藍芽管理權限"
                }
            )
            .setPositiveButton("授予權限") { dialog, _ ->
                dialog.dismiss()
                requestBluetoothPermissions()
            }
            .setNegativeButton("取消") { dialog, _ ->
                dialog.dismiss()
                permissionCallback?.onPermissionsDenied(getRequiredBluetoothPermissions().toList())
            }
            .setCancelable(false)
            .show()
    }
    
    /**
     * Shows dialog when permissions are permanently denied
     * Requirements: 5.4, 5.6
     */
    fun showPermissionDeniedDialog() {
        AlertDialog.Builder(activity)
            .setTitle("權限被拒絕")
            .setMessage(
                "藍芽權限對於列印功能是必需的。\n\n" +
                "由於權限已被拒絕，請前往應用設定頁面手動授予權限。"
            )
            .setPositiveButton("前往設定") { dialog, _ ->
                dialog.dismiss()
                openAppSettings()
            }
            .setNegativeButton("取消") { dialog, _ ->
                dialog.dismiss()
            }
            .setCancelable(true)
            .show()
    }
    
    /**
     * Opens the app settings page
     * Requirements: 5.6
     */
    private fun openAppSettings() {
        val intent = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
            data = Uri.fromParts("package", activity.packageName, null)
            flags = Intent.FLAG_ACTIVITY_NEW_TASK
        }
        activity.startActivity(intent)
    }
    
    /**
     * Handles the permission request result
     * Requirements: 5.4, 5.6
     * 
     * @param requestCode The request code passed to requestPermissions
     * @param permissions The requested permissions
     * @param grantResults The grant results for the corresponding permissions
     */
    fun onRequestPermissionsResult(
        requestCode: Int,
        permissions: Array<out String>,
        grantResults: IntArray
    ) {
        if (requestCode != BLUETOOTH_PERMISSION_REQUEST_CODE) {
            return
        }
        
        val deniedPermissions = mutableListOf<String>()
        val permanentlyDeniedPermissions = mutableListOf<String>()
        
        permissions.forEachIndexed { index, permission ->
            if (grantResults[index] != PackageManager.PERMISSION_GRANTED) {
                deniedPermissions.add(permission)
                
                // Check if permission is permanently denied
                if (!ActivityCompat.shouldShowRequestPermissionRationale(activity, permission)) {
                    permanentlyDeniedPermissions.add(permission)
                }
            }
        }
        
        when {
            deniedPermissions.isEmpty() -> {
                // All permissions granted
                permissionCallback?.onPermissionsGranted()
            }
            permanentlyDeniedPermissions.isNotEmpty() -> {
                // Some permissions permanently denied, show settings dialog
                showPermissionDeniedDialog()
                permissionCallback?.onPermissionsDenied(deniedPermissions)
            }
            else -> {
                // Permissions denied but can request again, show explanation
                showPermissionExplanationDialog()
            }
        }
    }
    
    /**
     * Checks if all required Bluetooth permissions are granted
     * Requirements: 5.5
     * 
     * @return true if all required permissions are granted, false otherwise
     */
    fun hasBluetoothPermissions(): Boolean {
        val permissions = getRequiredBluetoothPermissions()
        return permissions.all { permission ->
            ContextCompat.checkSelfPermission(activity, permission) == PackageManager.PERMISSION_GRANTED
        }
    }
    
    /**
     * Checks if a specific permission is granted
     * 
     * @param permission The permission to check
     * @return true if the permission is granted, false otherwise
     */
    fun isPermissionGranted(permission: String): Boolean {
        return ContextCompat.checkSelfPermission(activity, permission) == PackageManager.PERMISSION_GRANTED
    }
    
    /**
     * Checks if we should show rationale for a permission
     * 
     * @param permission The permission to check
     * @return true if rationale should be shown, false otherwise
     */
    fun shouldShowRequestPermissionRationale(permission: String): Boolean {
        return ActivityCompat.shouldShowRequestPermissionRationale(activity, permission)
    }
    
    /**
     * Determines which Bluetooth permissions are required based on Android version
     * Requirements: 5.2, 5.3
     * 
     * @return Array of required permission strings
     */
    private fun getRequiredBluetoothPermissions(): Array<String> {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            // Android 12+ (SDK 31+)
            arrayOf(
                Manifest.permission.BLUETOOTH_CONNECT,
                Manifest.permission.BLUETOOTH_SCAN
            )
        } else {
            // Android 11 and below
            arrayOf(
                Manifest.permission.BLUETOOTH,
                Manifest.permission.BLUETOOTH_ADMIN
            )
        }
    }
    
    /**
     * Filters the list of permissions to only those not yet granted
     * 
     * @param permissions Array of permissions to check
     * @return List of permissions that are not granted
     */
    private fun getMissingPermissions(permissions: Array<String>): List<String> {
        return permissions.filter { permission ->
            ContextCompat.checkSelfPermission(activity, permission) != PackageManager.PERMISSION_GRANTED
        }
    }
    
    /**
     * Checks if the Android version is 12 or above (SDK 31+)
     * 
     * @return true if running on Android 12+, false otherwise
     */
    fun isAndroid12OrAbove(): Boolean {
        return Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
    }
}
