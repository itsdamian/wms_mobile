# Deployment Checklist

This checklist ensures all steps are completed before deploying the WMS PDA Print Agent to production devices.

## Pre-Build Checklist

### Environment Setup
- [ ] Rust toolchain installed (rustc 1.70+)
- [ ] Android NDK installed and ANDROID_NDK_HOME set
- [ ] Rust Android targets installed:
  - [ ] aarch64-linux-android
  - [ ] armv7-linux-androideabi
- [ ] Gradle wrapper available (./gradlew)
- [ ] Java JDK 11+ installed

### Code Review
- [ ] All unit tests passing
- [ ] All integration tests passing
- [ ] Code reviewed and approved
- [ ] No TODO or FIXME comments in production code
- [ ] All debug logging removed or disabled
- [ ] No hardcoded credentials or sensitive data

### Configuration
- [ ] config.example.json updated with correct defaults
- [ ] WMS frontend URL configured correctly
- [ ] Rust agent port configured (default: 3100)
- [ ] Log level set appropriately (info for production)
- [ ] ProGuard rules reviewed and tested

## Build Checklist

### Rust Agent Build
- [ ] Run verification script: `.\rust-agent\verify-build-env.ps1`
- [ ] Build for ARM64: `cargo build --target aarch64-linux-android --release`
- [ ] Build for ARMv7: `cargo build --target armv7-linux-androideabi --release`
- [ ] Verify .so files generated:
  - [ ] target/aarch64-linux-android/release/librust_agent.so
  - [ ] target/armv7-linux-androideabi/release/librust_agent.so
- [ ] Check .so file sizes (should be < 5MB each)
- [ ] Run Rust tests: `cargo test --release`

### Android App Build
- [ ] Update version code in build.gradle.kts
- [ ] Update version name in build.gradle.kts
- [ ] Clean build: `.\gradlew clean`
- [ ] Build release APK: `.\gradlew assembleRelease`
- [ ] Verify APK generated: app/build/outputs/apk/release/app-release-unsigned.apk
- [ ] Check APK size (should be < 20MB)
- [ ] Run Android unit tests: `.\gradlew test`

### APK Signing
- [ ] Keystore file available and backed up
- [ ] Keystore password documented securely
- [ ] Sign APK with release keystore
- [ ] Verify signature: `apksigner verify app-release-signed.apk`
- [ ] Zipalign APK: `zipalign -v -p 4 app-release-signed.apk app-release-final.apk`
- [ ] Final APK size check

## Testing Checklist

### Functional Testing
- [ ] Install APK on test device
- [ ] App launches successfully
- [ ] Permissions requested correctly
- [ ] WebView loads and displays content
- [ ] Foreground service starts
- [ ] Rust agent process running
- [ ] HTTP server responding on port 3100
- [ ] Bluetooth connection established
- [ ] Print command sent successfully
- [ ] Printer receives and prints label

### Device Compatibility Testing
- [ ] Tested on Android 8.0 device
- [ ] Tested on Android 9.0 device
- [ ] Tested on Android 10 device
- [ ] Tested on Android 11 device
- [ ] Tested on Android 12+ device
- [ ] Tested on ARM64 device
- [ ] Tested on ARMv7 device (if supporting older devices)

### Performance Testing
- [ ] App startup time < 3 seconds
- [ ] Print request latency < 500ms
- [ ] Memory usage < 50MB idle
- [ ] No memory leaks after 100 print jobs
- [ ] CPU usage < 5% idle
- [ ] Battery drain acceptable

### Stability Testing
- [ ] App runs for 24 hours without crash
- [ ] Handles 1000+ print jobs
- [ ] Survives device sleep/wake
- [ ] Survives low memory conditions
- [ ] Survives Bluetooth on/off cycles
- [ ] Service restarts after crash

### Security Testing
- [ ] Rust agent only accepts localhost connections
- [ ] No sensitive data in logs
- [ ] Permissions minimal and justified
- [ ] ProGuard obfuscation working
- [ ] No exposed debug endpoints

## Documentation Checklist

### User Documentation
- [ ] README.md updated
- [ ] Installation guide complete
- [ ] Configuration guide complete
- [ ] Troubleshooting guide complete
- [ ] FAQ updated

### Technical Documentation
- [ ] API documentation complete
- [ ] Architecture diagrams updated
- [ ] Build instructions verified
- [ ] Testing guide complete
- [ ] Deployment guide complete

### Release Notes
- [ ] Version number documented
- [ ] New features listed
- [ ] Bug fixes listed
- [ ] Known issues documented
- [ ] Breaking changes highlighted
- [ ] Upgrade instructions provided

## Deployment Checklist

### Pre-Deployment
- [ ] Backup current production APK
- [ ] Notify users of upcoming update
- [ ] Schedule deployment window
- [ ] Prepare rollback plan
- [ ] Test deployment on staging devices

### Deployment
- [ ] Upload APK to distribution channel
- [ ] Update app store listing (if applicable)
- [ ] Update internal documentation
- [ ] Notify support team
- [ ] Monitor initial installations

### Post-Deployment
- [ ] Verify app installs correctly
- [ ] Monitor crash reports
- [ ] Monitor performance metrics
- [ ] Check user feedback
- [ ] Verify all features working
- [ ] Document any issues

## Rollback Plan

If critical issues are discovered:

1. **Immediate Actions**
   - [ ] Stop new installations
   - [ ] Notify users of issue
   - [ ] Assess severity and impact

2. **Rollback Steps**
   - [ ] Retrieve previous APK version
   - [ ] Re-sign if necessary
   - [ ] Deploy previous version
   - [ ] Verify rollback successful
   - [ ] Notify users of rollback

3. **Post-Rollback**
   - [ ] Document issue and cause
   - [ ] Create fix plan
   - [ ] Test fix thoroughly
   - [ ] Schedule new deployment

## Distribution Checklist

### Internal Distribution
- [ ] APK uploaded to internal server
- [ ] Download link shared with team
- [ ] Installation instructions provided
- [ ] Support contact information shared

### App Store Distribution (if applicable)
- [ ] Google Play Console account ready
- [ ] App listing created/updated
- [ ] Screenshots and descriptions updated
- [ ] Privacy policy link provided
- [ ] APK uploaded and reviewed
- [ ] Release notes added
- [ ] Staged rollout configured (recommended)

### Enterprise Distribution
- [ ] MDM system configured
- [ ] APK uploaded to MDM
- [ ] Device groups configured
- [ ] Installation policy set
- [ ] User training scheduled

## Monitoring Checklist

### Application Monitoring
- [ ] Crash reporting configured
- [ ] Analytics configured
- [ ] Performance monitoring enabled
- [ ] Error logging configured
- [ ] User feedback channel established

### Metrics to Track
- [ ] Installation count
- [ ] Active users
- [ ] Crash rate
- [ ] Print success rate
- [ ] Average print latency
- [ ] Bluetooth connection success rate
- [ ] Service uptime

## Support Checklist

### Support Resources
- [ ] Support email/channel established
- [ ] FAQ document available
- [ ] Troubleshooting guide accessible
- [ ] Known issues documented
- [ ] Support team trained

### Support Tools
- [ ] Remote logging access configured
- [ ] Device diagnostic tools available
- [ ] Issue tracking system ready
- [ ] Escalation process defined

## Compliance Checklist

### Legal
- [ ] Privacy policy reviewed
- [ ] Terms of service updated
- [ ] Open source licenses documented
- [ ] Third-party attributions included

### Security
- [ ] Security audit completed
- [ ] Vulnerability scan passed
- [ ] Penetration testing done (if required)
- [ ] Security incident response plan ready

### Quality
- [ ] Code quality standards met
- [ ] Test coverage adequate (>80%)
- [ ] Performance benchmarks met
- [ ] Accessibility requirements met (if applicable)

## Sign-Off

### Technical Sign-Off
- [ ] Developer: _________________ Date: _______
- [ ] QA Lead: __________________ Date: _______
- [ ] Tech Lead: ________________ Date: _______

### Business Sign-Off
- [ ] Product Manager: __________ Date: _______
- [ ] Project Manager: __________ Date: _______

### Final Approval
- [ ] Release Manager: __________ Date: _______

## Post-Release Review

Schedule a post-release review meeting within 1 week of deployment to:
- Review deployment process
- Discuss any issues encountered
- Identify improvements for next release
- Update this checklist based on learnings

---

## Quick Reference

### Build Commands
```bash
# Complete build
.\build-release.ps1

# Rust only
cd rust-agent
.\build-android.ps1

# Android only
.\gradlew assembleRelease
```

### Verification Commands
```bash
# Verify environment
.\rust-agent\verify-build-env.ps1

# Verify APK signature
apksigner verify app-release-signed.apk

# Check APK contents
unzip -l app-release-signed.apk
```

### Installation Commands
```bash
# Install on device
adb install app-release-signed.apk

# Install and replace
adb install -r app-release-signed.apk

# Uninstall
adb uninstall com.wms.pda.printAgent
```

### Debugging Commands
```bash
# View logs
adb logcat | grep "com.wms.pda.printAgent"

# Check service status
adb shell dumpsys activity services com.wms.pda.printAgent

# Check memory usage
adb shell dumpsys meminfo com.wms.pda.printAgent
```

## Emergency Contacts

- **Technical Lead**: [Name] - [Contact]
- **DevOps**: [Name] - [Contact]
- **Support Team**: [Email/Channel]
- **On-Call Engineer**: [Contact]

## Version History

| Version | Date | Changes | Deployed By |
|---------|------|---------|-------------|
| 1.0.0   | YYYY-MM-DD | Initial release | [Name] |
| | | | |

---

**Note**: This checklist should be reviewed and updated with each release to reflect lessons learned and process improvements.
