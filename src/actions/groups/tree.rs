use std::collections::HashMap;

use crate::models::KeycloakGroup;

/// The parent column of a top-level group.
pub const TOP_LEVEL: &str = " ";

/// Every group of a realm, loaded once, so paths and subtrees need no further queries.
pub struct Tree {
    groups: Vec<KeycloakGroup>,
    by_id: HashMap<String, usize>,
    children: HashMap<String, Vec<usize>>,
}

impl Tree {
    pub async fn load(realm_id: &str) -> laravel::Result<Tree> {
        let groups = KeycloakGroup::query()
            .filter(KeycloakGroup::realm_id.eq(realm_id))
            .order_by(KeycloakGroup::name)
            .get()
            .await?;
        let mut by_id = HashMap::new();
        let mut children: HashMap<String, Vec<usize>> = HashMap::new();

        for (index, group) in groups.iter().enumerate() {
            by_id.insert(group.id.clone(), index);
            children.entry(group.parent_group.clone()).or_default().push(index);
        }

        Ok(Tree {
            groups,
            by_id,
            children,
        })
    }

    pub fn get(&self, id: &str) -> Option<&KeycloakGroup> {
        self.by_id.get(id).map(|index| &self.groups[*index])
    }

    pub fn all(&self) -> &[KeycloakGroup] {
        &self.groups
    }

    /// Direct children ordered by name; pass `TOP_LEVEL` for the top-level groups.
    pub fn children(&self, parent: &str) -> Vec<&KeycloakGroup> {
        self.children
            .get(parent)
            .map(|indexes| indexes.iter().map(|index| &self.groups[*index]).collect())
            .unwrap_or_default()
    }

    pub fn parent_id(&self, id: &str) -> Option<&str> {
        self.get(id)
            .map(|group| group.parent_group.as_str())
            .filter(|parent| *parent != TOP_LEVEL)
    }

    pub fn path(&self, id: &str) -> String {
        let mut names = Vec::new();
        let mut current = Some(id);

        while let Some(group) = current.and_then(|id| self.get(id)) {
            names.push(group.name.as_deref().unwrap_or_default().replace('/', "~/"));

            if names.len() > self.groups.len() {
                break;
            }

            current = self.parent_id(&group.id);
        }

        names.reverse();

        format!("/{}", names.join("/"))
    }

    /// Every group below `id`, parents before children.
    pub fn descendants(&self, id: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut pending = vec![id.to_string()];

        while let Some(next) = pending.pop() {
            for child in self.children(&next) {
                found.push(child.id.clone());
                pending.push(child.id.clone());
            }
        }

        found
    }

    /// True when `id` is `ancestor` itself or lies below it.
    pub fn is_within(&self, ancestor: &str, id: &str) -> bool {
        let mut current = Some(id);
        let mut steps = 0;

        while let Some(group) = current {
            if group == ancestor {
                return true;
            }

            steps += 1;

            if steps > self.groups.len() {
                return false;
            }

            current = self.parent_id(group);
        }

        false
    }
}
