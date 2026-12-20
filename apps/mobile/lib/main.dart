import 'package:flutter/material.dart';
import 'bridge_contract.dart';

void main() {
  runApp(const PaisaSaathiMobileApp());
}

// Strict Google Stitch design tokens (100% offline, zero remote fonts/CDNs)
const Color _psPrimary = Color(0xFF124734);
const Color _psSurface = Color(0xFFF7F5F0);
const Color _psCard = Color(0xFFFFFFFF);
const Color _psInk = Color(0xFF18201C);
const Color _psMuted = Color(0xFF435049);
const Color _psPrivacyBg = Color(0xFFE7F0EB);
const Color _psOutline = Color(0xFFD4CFC5);

/// Senior-citizen-first mobile shell (Android & iOS) matching the Stitch design system.
/// Zero cloud sync, zero telemetry, zero fake balances, 18px+ typography, 56px targets.
class PaisaSaathiMobileApp extends StatelessWidget {
  const PaisaSaathiMobileApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Paisa Saathi',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        useMaterial3: true,
        scaffoldBackgroundColor: _psSurface,
        colorScheme: const ColorScheme.light(
          primary: _psPrimary,
          onPrimary: Colors.white,
          surface: _psSurface,
          onSurface: _psInk,
          outline: _psOutline,
        ),
        textTheme: const TextTheme(
          headlineMedium: TextStyle(fontSize: 24, fontWeight: FontWeight.w700, color: _psInk),
          titleLarge: TextStyle(fontSize: 20, fontWeight: FontWeight.w700, color: _psInk),
          bodyLarge: TextStyle(fontSize: 19, height: 1.5, color: _psInk),
          bodyMedium: TextStyle(fontSize: 17, height: 1.45, color: _psMuted),
        ),
        cardTheme: CardThemeData(
          color: _psCard,
          elevation: 0,
          shape: RoundedRectangleBorder(
            borderRadius: BorderRadius.circular(12),
            side: const BorderSide(color: _psOutline),
          ),
        ),
      ),
      home: const MobileHomeShell(),
    );
  }
}

class MobileHomeShell extends StatefulWidget {
  const MobileHomeShell({super.key});

  @override
  State<MobileHomeShell> createState() => _MobileHomeShellState();
}

class _MobileHomeShellState extends State<MobileHomeShell> {
  int _index = 0;

  Widget _buildPrivacyStrip() {
    return Container(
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
              '${OfflinePrivacyPolicy.badgeTextEn} · Offline',
              style: TextStyle(fontSize: 14, fontWeight: FontWeight.w600, color: _psPrimary),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildSummaryCard(String title, String body, {String? actionLabel}) {
    return Card(
      margin: const EdgeInsets.only(bottom: 14),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(title, style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w700, color: _psInk)),
            const SizedBox(height: 8),
            Text(body, style: const TextStyle(fontSize: 18, height: 1.45, color: _psMuted)),
            if (actionLabel != null) ...[
              const SizedBox(height: 16),
              SizedBox(
                width: double.infinity,
                height: 56,
                child: ElevatedButton.icon(
                  style: ElevatedButton.styleFrom(
                    backgroundColor: _psPrimary,
                    foregroundColor: Colors.white,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
                  ),
                  onPressed: () {
                    ScaffoldMessenger.of(context).showSnackBar(
                      const SnackBar(
                        content: Text('Rust C-ABI native bridge is not yet linked into this mobile shell.'),
                      ),
                    );
                  },
                  icon: const Icon(Icons.upload_file),
                  label: Text(actionLabel, style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w600)),
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _buildBody() {
    switch (_index) {
      case 0:
        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            const Padding(
              padding: EdgeInsets.only(bottom: 12),
              child: Text(
                'My Money Today',
                style: TextStyle(fontSize: 26, fontWeight: FontWeight.w700, color: _psInk),
              ),
            ),
            _buildSummaryCard(
              'No statements added yet',
              'Calm, clear totals from your saved statements will appear here once the Rust mobile bridge is linked.',
              actionLabel: 'Add Statement',
            ),
            _buildSummaryCard(
              'Ask Paisa Saathi',
              'Ask in plain words — answers come strictly from your saved local records on this phone.',
            ),
          ],
        );
      case 1:
        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            const Padding(
              padding: EdgeInsets.only(bottom: 12),
              child: Text(
                'My Money',
                style: TextStyle(fontSize: 26, fontWeight: FontWeight.w700, color: _psInk),
              ),
            ),
            _buildSummaryCard(
              'Bank Accounts & Deposits',
              'No accounts recorded yet. Zero placeholder or sample balances are displayed.',
            ),
          ],
        );
      case 2:
        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            const Padding(
              padding: EdgeInsets.only(bottom: 12),
              child: Text(
                'Calendar',
                style: TextStyle(fontSize: 26, fontWeight: FontWeight.w700, color: _psInk),
              ),
            ),
            _buildSummaryCard(
              'Upcoming Payments',
              'No upcoming reminders yet.',
            ),
          ],
        );
      default:
        return ListView(
          padding: const EdgeInsets.all(16),
          children: [
            const Padding(
              padding: EdgeInsets.only(bottom: 12),
              child: Text(
                'Settings',
                style: TextStyle(fontSize: 26, fontWeight: FontWeight.w700, color: _psInk),
              ),
            ),
            _buildSummaryCard(
              'Privacy & Storage',
              '100% offline-first. No cloud sync, no analytics, and no remote fonts.',
            ),
            _buildSummaryCard(
              'Languages & Readability',
              'Supports English, Hindi, Marathi, and Gujarati language packs from the shared Rust core.',
            ),
          ],
        );
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        backgroundColor: _psCard,
        surfaceTintColor: Colors.transparent,
        title: const Text(
          'Paisa Saathi',
          style: TextStyle(fontSize: 22, fontWeight: FontWeight.w700, color: _psPrimary),
        ),
        bottom: PreferredSize(
          preferredSize: const Size.fromHeight(42),
          child: _buildPrivacyStrip(),
        ),
      ),
      body: _buildBody(),
      bottomNavigationBar: NavigationBar(
        height: 76,
        backgroundColor: _psCard,
        indicatorColor: _psPrivacyBg,
        selectedIndex: _index,
        onDestinationSelected: (i) => setState(() => _index = i),
        destinations: const [
          NavigationDestination(
            icon: Icon(Icons.home_outlined),
            selectedIcon: Icon(Icons.home, color: _psPrimary),
            label: 'Home',
          ),
          NavigationDestination(
            icon: Icon(Icons.account_balance_wallet_outlined),
            selectedIcon: Icon(Icons.account_balance_wallet, color: _psPrimary),
            label: 'Money',
          ),
          NavigationDestination(
            icon: Icon(Icons.calendar_today_outlined),
            selectedIcon: Icon(Icons.calendar_today, color: _psPrimary),
            label: 'Calendar',
          ),
          NavigationDestination(
            icon: Icon(Icons.settings_outlined),
            selectedIcon: Icon(Icons.settings, color: _psPrimary),
            label: 'Settings',
          ),
        ],
      ),
    );
  }
}
