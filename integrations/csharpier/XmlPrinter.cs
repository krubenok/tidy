using System.Text;
using System.Xml;
using Microsoft.CodeAnalysis;

namespace CSharpier.Cli;

// Keep the original XML spelling, including namespace prefixes, entities and attribute
// quotes. XmlReader validates the document and supplies boundaries for the layout pass.
internal static class XmlPrinter
{
    private sealed class Node(string tag, int start)
    {
        public string Tag = tag;
        public int Start = start;
        public int End;
        public string Close = "";
        public bool Preserve;
        public bool Raw;
        public List<Node> Children = new();
    }

    internal static CodeFormatterResult Format(string text, PrinterOptions options)
    {
        if (string.IsNullOrWhiteSpace(text))
            return new() { Code = text };
        try
        {
            var root = Read(text, options);
            if (root.Raw)
                return new() { Code = text };
            var output = new StringBuilder(text.Length);
            var line = text.IndexOf('\n');
            var eol =
                options.EndOfLine == EndOfLine.CRLF
                || options.EndOfLine == EndOfLine.Auto && line > 0 && text[line - 1] == '\r'
                    ? "\r\n"
                    : "\n";
            var unit = options.UseTabs ? "\t" : new string(' ', options.IndentSize);
            void Print(Node node, string indent)
            {
                var top = node == root;
                var inner = top ? "" : indent + unit;
                if (node.Raw)
                {
                    output.Append(text, node.Start, node.End - node.Start);
                    return;
                }
                output.Append(Layout(node, inner, indent, eol, options.Width));
                if (node.Preserve)
                {
                    output.Append(
                        text,
                        node.Start + node.Tag.Length,
                        node.End - node.Start - node.Tag.Length
                    );
                    return;
                }
                if (node.Children.Count == 0)
                {
                    output.Append(node.Close);
                    return;
                }
                var inline =
                    !top
                    && node.Children.Count > 1
                    && options.XmlWhitespaceSensitivity == XmlWhitespaceSensitivity.Strict;
                var previous = -1;
                foreach (var child in node.Children)
                {
                    if (previous >= 0 && child.Start != previous)
                        inline = false;
                    previous = child.End;
                }
                previous = -1;
                foreach (var child in node.Children)
                {
                    if (
                        !inline
                        && (
                            previous < 0
                            || previous != child.Start
                            || options.XmlWhitespaceSensitivity == XmlWhitespaceSensitivity.Ignore
                        )
                    )
                    {
                        if (!top || previous >= 0)
                            output.Append(eol);
                        if (
                            previous >= 0
                            && text.AsSpan(previous, child.Start - previous).Count('\n') > 1
                        )
                            output.Append(eol);
                        output.Append(inner);
                    }
                    Print(child, inner);
                    previous = child.End;
                }
                if (!inline && !top)
                    output.Append(eol).Append(indent);
                output.Append(node.Close);
            }
            Print(root, "");
            output.Append(eol);
            return new() { Code = output.ToString() };
        }
        catch (XmlException ex)
        {
            var error = new DiagnosticDescriptor(
                "XML001",
                "Invalid XML",
                "{0}",
                "XML",
                DiagnosticSeverity.Error,
                true
            );
            return new()
            {
                Code = text,
                ErrorDiagnostics = [Diagnostic.Create(error, Location.None, ex.Message)],
            };
        }
    }

    private static string Layout(Node node, string inner, string indent, string eol, int width)
    {
        var tag = node.Tag;
        if (!tag.Contains('=') || tag[1] is '!' or '?')
            return tag;
        var parts = new List<string>();
        var i = 1;
        while (!char.IsWhiteSpace(tag[i]))
            i++;
        parts.Add(tag[..i]);
        while (i < tag.Length)
        {
            while (char.IsWhiteSpace(tag[i]))
                i++;
            if (tag[i] is '>' or '/')
                break;
            var start = i;
            while (tag[i] is not ('"' or '\''))
                i++;
            i = tag.IndexOf(tag[i], i + 1) + 1;
            parts.Add(tag[start..i]);
        }
        var flat = string.Join(" ", parts);
        var end = tag[i] == '/' ? " />" : ">";
        if (node.Preserve)
        {
            var tail = node.End - node.Start - tag.Length;
            if (indent.Length + flat.Length + 1 + tail <= width)
                return flat + ">";
            if (indent.Length + flat.Length > width)
                flat = string.Join(eol + inner, parts);
            return flat + eol + inner + ">";
        }
        if (indent.Length + flat.Length + end.Length <= width || parts.Count == 2)
            return flat + end;
        return string.Join(eol + inner, parts) + eol + indent + end.TrimStart();
    }

    private static Node Read(string text, PrinterOptions options)
    {
        using var reader = XmlReader.Create(
            new StringReader(text),
            new XmlReaderSettings { XmlResolver = null, DtdProcessing = DtdProcessing.Prohibit }
        );
        var root = new Node("", 0) { End = text.Length };
        var stack = new Stack<Node>();
        stack.Push(root);
        int pos = 0;
        while (reader.Read())
        {
            var parent = stack.Peek();
            if (reader.NodeType == XmlNodeType.Whitespace)
                continue;
            if (reader.NodeType is XmlNodeType.Text or XmlNodeType.SignificantWhitespace)
            {
                parent.Preserve = true;
                continue;
            }
            int start = text.IndexOf('<', pos);
            int end;
            var delimiter = reader.NodeType switch
            {
                XmlNodeType.XmlDeclaration or XmlNodeType.ProcessingInstruction => "?>",
                XmlNodeType.Comment => "-->",
                XmlNodeType.CDATA => "]]>",
                _ => null,
            };
            if (delimiter != null)
                end = text.IndexOf(delimiter, start, StringComparison.Ordinal) + delimiter.Length;
            else
            {
                end = start + 1;
                while (text[end] != '>')
                {
                    if (text[end] is '"' or '\'')
                        end = text.IndexOf(text[end], end + 1);
                    end++;
                }
                end++;
            }
            pos = end;
            if (reader.NodeType == XmlNodeType.EndElement)
            {
                if (parent.Children.Count == 0 && start > parent.Start + parent.Tag.Length)
                    parent.Preserve = true;
                parent.Close = text[start..end];
                parent.End = end;
                stack.Pop();
                continue;
            }
            var tag = text[start..end];
            if (reader.IsEmptyElement)
                tag = tag[..^2].TrimEnd() + " />";
            var node = new Node(tag, start)
            {
                End = end,
                Raw = reader.XmlSpace == XmlSpace.Preserve,
            };
            if (
                reader.NodeType == XmlNodeType.Comment
                && (
                    tag.Contains("csharpier-ignore", StringComparison.OrdinalIgnoreCase)
                    || !options.IncludeGenerated
                        && tag.Contains("<auto-generated", StringComparison.OrdinalIgnoreCase)
                )
            )
                root.Raw = true;
            if (reader.NodeType == XmlNodeType.CDATA)
                parent.Preserve = true;
            parent.Children.Add(node);
            if (reader.NodeType == XmlNodeType.Element && !reader.IsEmptyElement)
            {
                if (stack.Count > 512)
                    throw new XmlException("XML nesting exceeds 512 levels.");
                stack.Push(node);
            }
        }
        return root;
    }
}
