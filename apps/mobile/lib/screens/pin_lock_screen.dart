import 'package:flutter/material.dart';
import '../bridge_contract.dart';

const Color _psPrimary = Color(0xFF124734);
const Color _psSurface = Color(0xFFF7F5F0);
const Color _psCard = Color(0xFFFFFFFF);
const Color _psInk = Color(0xFF18201C);
const Color _psMuted = Color(0xFF435049);
const Color _psPrivacyBg = Color(0xFFE7F0EB);
const Color _psOutline = Color(0xFFD4CFC5);

/// Mobile PIN lock screen matching the Stitch design system (56px targets).
/// Real authentication MUST delegate to `PaisaSaathiRustBridge.unlockWithPin`.
class PinLockScreen extends StatefulWidget {
  final Future<bool> Function(String pin) onVerifyPin;

  const PinLockScreen({super.key, required this.onVerifyPin});

  @override
  State<PinLockScreen> createState() => _PinLockScreenState();
}

class _PinLockScreenState extends State<PinLockScreen> {
  final _controller = TextEditingController();
  String? _error;
  bool _busy = false;
  bool _obscure = true;

  Future<void> _submit() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    final ok = await widget.onVerifyPin(_controller.text);
    if (!mounted) return;
    setState(() {
      _busy = false;
      if (!ok) {
        _error = 'Could not unlock. Check your PIN or wait if rate-limited.';
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: _psSurface,
      body: SafeArea(
        child: Column(
          children: [
            Container(
              width: double.infinity,
              padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
              decoration: const BoxDecoration(
                color: _psPrivacyBg,
                border: Border(bottom: BorderSide(color: _psOutline)),
              ),
              child: const Row(
                children: [
                  Icon(Icons.verified_user, size: 20, color: _psPrimary),
                  SizedBox(width: 8),
                  Expanded(
                    child: Text(
                      OfflinePrivacyPolicy.badgeTextEn,
                      style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: _psPrimary),
                    ),
                  ),
                ],
              ),
            ),
            Expanded(
              child: Center(
                child: Padding(
                  padding: const EdgeInsets.all(24),
                  child: Card(
                    color: _psCard,
                    elevation: 0,
                    shape: RoundedRectangleBorder(
                      borderRadius: BorderRadius.circular(12),
                      side: const BorderSide(color: _psOutline),
                    ),
                    child: Padding(
                      padding: const EdgeInsets.all(24),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Container(
                            width: 52,
                            height: 52,
                            alignment: Alignment.center,
                            decoration: BoxDecoration(
                              color: _psPrivacyBg,
                              borderRadius: BorderRadius.circular(12),
                            ),
                            child: const Icon(Icons.lock_outline, color: _psPrimary, size: 28),
                          ),
                          const SizedBox(height: 16),
                          const Text(
                            'Paisa Saathi is Locked',
                            style: TextStyle(fontSize: 24, fontWeight: FontWeight.bold, color: _psInk),
                          ),
                          const SizedBox(height: 6),
                          const Text(
                            'Enter your PIN to open your records on this device.',
                            style: TextStyle(fontSize: 17, color: _psMuted),
                          ),
                          const SizedBox(height: 18),
                          TextField(
                            controller: _controller,
                            obscureText: _obscure,
                            keyboardType: TextInputType.number,
                            style: const TextStyle(fontSize: 20),
                            decoration: InputDecoration(
                              labelText: 'PIN',
                              border: const OutlineInputBorder(),
                              suffixIcon: IconButton(
                                icon: Icon(_obscure ? Icons.visibility : Icons.visibility_off),
                                onPressed: () => setState(() => _obscure = !_obscure),
                              ),
                            ),
                          ),
                          if (_error != null) ...[
                            const SizedBox(height: 12),
                            Container(
                              padding: const EdgeInsets.all(12),
                              decoration: BoxDecoration(
                                color: const Color(0xFFFFDAD6),
                                borderRadius: BorderRadius.circular(8),
                                border: Border.all(color: const Color(0xFFBA1A1A)),
                              ),
                              child: Text(
                                _error!,
                                style: const TextStyle(color: Color(0xFF410002), fontWeight: FontWeight.w600),
                              ),
                            ),
                          ],
                          const SizedBox(height: 18),
                          SizedBox(
                            height: 56,
                            child: ElevatedButton(
                              style: ElevatedButton.styleFrom(
                                backgroundColor: _psPrimary,
                                foregroundColor: Colors.white,
                                shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                              ),
                              onPressed: _busy ? null : _submit,
                              child: Text(
                                _busy ? 'Checking...' : 'Unlock',
                                style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w600),
                              ),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
