# StoryForge Pro - Development Tasks

## Repository Organization

### Completed Cleanup
- Removed main_backup.rs (backup file)
- Removed duplicate todo.md
- Cleaned .pytest_cache directory

### Pending Tasks
- [ ] Verify all module imports are correct
- [ ] Ensure proper module organization in src/

## Git Preparation

### Initial Commit
- [ ] Stage all relevant files
- [ ] Create initial commit with professional message
- [ ] Push to Throthgare/storyforge-pro repository

### Commit Message Format
```
<type>(<scope>): <subject>

<body>

<footer>
```

Types:
- feat: A new feature
- fix: A bug fix
- docs: Documentation only changes
- style: Changes that do not affect the meaning of the code (white-space, formatting, etc)
- refactor: A code change that neither fixes a bug nor adds a feature
- perf: A code change that improves performance
- test: Adding missing tests or correcting existing tests
- chore: Changes to the build process or auxiliary tools

Example:
```
feat(interaction): Add node selection and drag handling

- Implement click detection for node selection
- Add drag-and-drop functionality for node repositioning
- Support multi-select with marquee tool

Closes #1
```

## Quality Standards

- No emojis in commit messages or code comments
- Follow Rust naming conventions (snake_case for functions/variables, PascalCase for types)
- Maintain consistent code style using rustfmt
- Ensure all tests pass before push
- Use meaningful variable and function names
- Add documentation comments for public APIs

## Code Review Checklist

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] No unused imports or variables
- [ ] Proper error handling
- [ ] No magic numbers - use constants
- [ ] Functions are small and focused
- [ ] Meaningful names for variables and functions
- [ ] Comments explain "why" not "what"

## Next Steps After Push

- Verify remote repository updates
- Test clone functionality
- Document any configuration needed
- Set up CI/CD pipeline for automated testing

