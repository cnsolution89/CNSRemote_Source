import 'package:flutter/material.dart';

/// CNS Remote: the rounded card used on the home page.
class CnsCard extends StatelessWidget {
  const CnsCard({Key? key, required this.child, this.padding})
      : super(key: key);

  final Widget child;
  final EdgeInsetsGeometry? padding;

  static Color background(BuildContext context) =>
      Theme.of(context).brightness == Brightness.dark
          ? const Color(0xFF1C1F26)
          : Colors.white;

  static Color border(BuildContext context) =>
      Theme.of(context).brightness == Brightness.dark
          ? const Color(0xFF2A2E37)
          : const Color(0xFFDDE1E8);

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: padding ?? const EdgeInsets.fromLTRB(24, 20, 24, 20),
      decoration: BoxDecoration(
        color: background(context),
        border: Border.all(color: border(context)),
        borderRadius: BorderRadius.circular(16),
      ),
      child: child,
    );
  }
}
