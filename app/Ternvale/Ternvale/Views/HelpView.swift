import SwiftUI

struct HelpView: View {
    var body: some View {
        TabView {
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    Text("help.title").font(.largeTitle.weight(.semibold))
                    Text("help.body1")
                    Text("help.body2")
                    Text("help.body3")
                }
                .padding()
            }
            .tabItem { Text("help.title") }
            ReleaseNotesView()
                .tabItem { Text("app.releaseNotes") }
        }
        .frame(minWidth: 640, minHeight: 480)
        .ternvaleChrome()
    }
}

struct ReleaseNotesView: View {
    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 8) {
                Text("app.releaseNotes").font(.title)
                Text("help.release.version")
                    .font(.headline)
                Text(Date(), style: .date)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Text("help.release.body")
                Text("help.release.full")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
            .padding()
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}
