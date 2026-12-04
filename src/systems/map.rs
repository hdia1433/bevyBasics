use bevy::prelude::*;

pub fn spawnMap(mut commands: Commands, mut meshAssets: ResMut<Assets<Mesh>>, mut materialAssets: ResMut<Assets<StandardMaterial>>)
{
    commands.spawn(DirectionalLight::default());
    let ballMesh: Handle<Mesh> = meshAssets.add(Sphere::new(1.));

    for h in 0..16
    {
        let colour: Color = Color::hsl((h as f32 / 16.) * 360., 1., 0.5);
        let ballMaterial: Handle<StandardMaterial> = materialAssets.add(StandardMaterial
        {
            base_color: colour,
            ..Default::default()
        });

        commands.spawn(
        (
            Transform::from_translation(Vec3::new((-8. + h as f32) * 2., 0., -50.)),
            Mesh3d(ballMesh.clone()),
            MeshMaterial3d(ballMaterial)
        ));
    }
}